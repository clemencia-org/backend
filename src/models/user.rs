use crate::{entities, error};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;
use sha2::Digest;
use tracing::debug;
use uuid::Uuid;

#[derive(Serialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub languages: Vec<(u8, u8)>,
}

impl From<entities::user::Model> for User {
    fn from(user: entities::user::Model) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            password: user.password,
            languages: user.languages,
        }
    }
}

#[derive(Serialize)]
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

fn hash_password(password: &str) -> Result<String, error::Code> {
    let salt = argon2::password_hash::try_generate_salt()?;
    Ok(Argon2::default()
        .hash_password_with_salt(password.as_bytes(), &salt)?
        .to_string())
}

pub async fn issue_token(db: &sea_orm::DatabaseConnection, id: i64) -> anyhow::Result<String> {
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

    let active = entities::auth_token::ActiveModel {
        jti: sea_orm::Set(jti),
        id: sea_orm::Set(id),
        hash: sea_orm::Set(hash_token(&token)),
        expires: sea_orm::Set(expires.into()),
    };

    active.insert(db).await?;

    Ok(token)
}

impl User {
    pub fn new(username: String, email: String, password: String) -> Result<Self, error::Code> {
        Ok(User {
            id: 0,
            username,
            email,
            password: hash_password(&password)?,
            languages: Vec::new(),
        })
    }

    pub async fn find_in_db(
        db: &sea_orm::DatabaseConnection,
        username: String,
    ) -> Result<Self, error::Code> {
        let user = entities::user::Entity::find()
            .filter(entities::user::Column::Username.eq(username))
            .one(db)
            .await?;

        match user {
            Some(model) => Ok(model.into()),
            None => Err(error::Code::UserNotFound),
        }
    }

    pub async fn register_in_db(
        self,
        db: &sea_orm::DatabaseConnection,
    ) -> Result<Self, error::Code> {
        let active = entities::user::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            username: sea_orm::Set(self.username),
            email: sea_orm::Set(self.email),
            password: sea_orm::Set(self.password),
        };

        let inserted = active
            .insert(db)
            .await
            .inspect_err(|e| debug!("Inserting user failed: {e}"))?;

        let mut user: User = inserted.into();
        user.languages = self.languages;
        Ok(user)
    }

    pub async fn verify_password(
        &self,
        db: &sea_orm::DatabaseConnection,
        password: String,
    ) -> Result<bool, error::Code> {
        let Some(model) = entities::user::Entity::find_by_id(self.id).one(db).await? else {
            return Ok(false);
        };

        let hash = argon2::PasswordHash::new(&model.password)?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok())
    }
}
