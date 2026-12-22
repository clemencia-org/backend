use crate::error;
use crate::error::Code::UserNotFound;
use crate::response;
use argon2::{Argon2, PasswordHasher};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Digest;
use sqlx::postgres;
use std::io::Cursor;
use tracing::{debug, error, instrument};
use uuid::Uuid;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    #[serde(skip_serializing)]
    pub password: String,
    #[sqlx(skip)]
    pub languages: Vec<(u8, u8)>,
}

#[derive(Serialize, Deserialize)]
struct UserRegisterationResponse {
    pub user: User,
    pub token: String,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    pub sub: String,
    pub jti: Uuid,
    pub exp: usize,
}

fn hash_token(token: &str) -> String {
    let mut hasher = sha2::Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = argon2::password_hash::try_generate_salt()?;
    Ok(Argon2::default()
        .hash_password_with_salt(password.as_bytes(), &salt)?
        .to_string())
}

async fn issue_token(pool: &postgres::PgPool, id: i64) -> anyhow::Result<String> {
    let jti = Uuid::new_v4();
    let expires = chrono::Utc::now() + chrono::TimeDelta::minutes(120);

    let claims = Claims {
        sub: id.to_string(),
        jti,
        exp: expires.timestamp() as usize,
    };

    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");

    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(secret.as_bytes())?,
    )?;

    sqlx::query!(
        r#"
        INSERT INTO auth_tokens (jti, id, hash, expires)
        VALUES ($1, $2, $3, $4)
        "#,
        jti,
        id,
        hash_token(&token),
        expires
    )
    .execute(pool)
    .await
    .inspect_err(|e| debug!("inserting auth token failed: {e}"))?;

    Ok(token)
}

impl User {
    pub fn new(name: String, password: String) -> Result<Self, error::Code> {
        Ok(User {
            id: 0,
            name,
            password: hash_password(&password)?,
            languages: Vec::new(),
        })
    }

    pub async fn find_in_db(pool: &postgres::PgPool, name: String) -> Result<Self, error::Code> {
        let user =
            sqlx::query_as::<_, User>("SELECT id, name, password FROM users WHERE name = $1")
                .bind(name)
                .fetch_optional(pool)
                .await?;

        match user {
            Some(user) => Ok(user),
            None => Err(UserNotFound),
        }
    }

    pub async fn register_in_db(self, pool: &postgres::PgPool) -> Result<Self, error::Code> {
        sqlx::query!(
            r#"
            INSERT INTO users (name, password)
            VALUES ($1, $2)
            "#,
            self.name,
            self.password
        )
        .execute(pool)
        .await
        .inspect_err(|e| debug!("Inserting user failed: {e}"))?;

        Ok(self)
    }
}

impl response::Response<Cursor<Vec<u8>>> {
    pub fn from_user(user: User) -> Self {
        response::Response::from_json(response::HttpStatus::Success, json!(user))
    }

    pub async fn new_user(pool: &postgres::PgPool, name: String, password: String) -> Self {
        async fn inner(
            pool: &postgres::PgPool,
            name: String,
            password: String,
        ) -> Result<response::Response<Cursor<Vec<u8>>>, error::Code> {
            let user = User::new(name, password).inspect_err(|_| debug!("new user failed"))?;
            let user = user.register_in_db(pool).await?;
            let token = issue_token(pool, user.id).await?;

            let user = User::find_in_db(pool, user.name).await?; // Cannot fail

            Ok(response::Response::from_json(
                response::HttpStatus::Success,
                json!(UserRegisterationResponse { user, token }),
            ))
        }

        match inner(pool, name, password).await {
            Ok(resp) => resp,
            Err(e) => response::Response::from_error(response::HttpStatus::InternalServerError, e),
        }
    }
}
