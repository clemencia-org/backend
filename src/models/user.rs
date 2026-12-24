use crate::{entities, error};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use axum::response::IntoResponse;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;
use tracing::debug;

#[derive(Serialize)]
pub enum Role {
    Member,
    Premium,
    Admin,
}

#[derive(Serialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub name: Option<String>,
    pub surname: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub languages: Vec<(u8, u8)>,
    pub role: Role,
    pub courses: Vec<i16>,
}

impl From<i16> for Role {
    fn from(value: i16) -> Self {
        match value {
            0 => Self::Member,
            1 => Self::Premium,
            _ => Self::Admin,
        }
    }
}

impl From<entities::user::Model> for User {
    fn from(user: entities::user::Model) -> Self {
        Self {
            id: user.id,
            username: user.username,
            name: user.name,
            surname: user.surname,
            created_at: user.created_at.into(),
            email: user.email,
            password: user.password,
            languages: user.languages,
            role: user.role.into(),
            courses: user.courses,
        }
    }
}

fn hash_password(password: &str) -> Result<String, error::Code> {
    let salt = argon2::password_hash::try_generate_salt()?;
    Ok(Argon2::default()
        .hash_password_with_salt(password.as_bytes(), &salt)?
        .to_string())
}

impl Into<axum::response::Response> for User {
    fn into(self) -> axum::response::Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}

impl User {
    pub fn new(username: String, email: String, password: String) -> Result<Self, error::Code> {
        Ok(User {
            id: 0,
            username,
            name: None,
            surname: None,
            created_at: chrono::Utc::now(),
            email,
            password: hash_password(&password)?,
            languages: Vec::new(),
            role: Role::Member,
            courses: Vec::new(),
        })
    }

    pub async fn find_by_id(
        db: &sea_orm::DatabaseConnection,
        id: i64,
    ) -> Result<Self, error::Code> {
        debug!("Attempting to find user with id: {id}");

        let user = entities::user::Entity::find()
            .filter(entities::user::Column::Id.eq(id))
            .one(db)
            .await
            .inspect_err(|e| debug!("Could not find user with id {id}: {e}"))?;

        match user {
            Some(model) => Ok(model.into()),
            None => Err(error::Code::UserNotFound),
        }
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
            name: sea_orm::Set(None),
            surname: sea_orm::Set(None),
            created_at: sea_orm::Set(chrono::Utc::now().into()),
            email: sea_orm::Set(self.email),
            password: sea_orm::Set(self.password),
            role: sea_orm::Set(Role::Member as i16),
            courses: sea_orm::Set(Vec::new()),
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
