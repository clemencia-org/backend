use crate::{entities, error};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tracing::debug;

#[derive(Serialize)]
pub struct RefreshToken {
    pub id: i64,
    pub user_id: i64,
    pub hash: String,
    pub expires: chrono::DateTime<chrono::Utc>,
}

impl From<entities::refresh_token::Model> for RefreshToken {
    fn from(token: entities::refresh_token::Model) -> Self {
        Self {
            id: token.id,
            user_id: token.user_id,
            hash: token.hash,
            expires: token.expires.into(),
        }
    }
}

pub type RawToken = [u8; 32];

impl RefreshToken {
    pub async fn new(
        db: &sea_orm::DatabaseConnection,
        user_id: i64,
        expiry: chrono::TimeDelta,
    ) -> Result<RawToken, error::Code> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes)?;

        let active = entities::refresh_token::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            user_id: sea_orm::Set(user_id),
            hash: sea_orm::Set(hex::encode(Sha256::digest(hex::encode(bytes).as_bytes()))),
            expires: sea_orm::Set((chrono::Utc::now() + expiry).into()),
        };

        active
            .insert(db)
            .await
            .inspect_err(|e| debug!("Inserting refresh token failed: {e}"))?;

        Ok(bytes)
    }

    pub async fn rotate(
        db: &sea_orm::DatabaseConnection,
        user_id: i64,
        expiry: chrono::TimeDelta,
        old: RawToken,
    ) -> Result<RawToken, error::Code> {
        let old_hash = hex::encode(Sha256::digest(hex::encode(old).as_bytes()));
        let old_token = entities::refresh_token::Entity::find()
            .filter(entities::refresh_token::Column::Hash.eq(old_hash))
            .one(db)
            .await?;

        if old_token.clone().is_none() || old_token.clone().unwrap().user_id != user_id {
            return Err(error::Code::InvalidRefreshToken);
        }

        let old_token = old_token.unwrap();

        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes)?;

        let active = entities::refresh_token::ActiveModel {
            id: sea_orm::Set(old_token.id),
            user_id: sea_orm::Set(user_id),
            hash: sea_orm::Set(hex::encode(Sha256::digest(hex::encode(bytes)))),
            expires: sea_orm::Set((chrono::Utc::now() + expiry).into()),
        };

        active
            .update(db)
            .await
            .inspect_err(|e| debug!("Updating refresh token failed: {e}"))?;

        Ok(bytes)
    }

    pub async fn verify(
        db: &sea_orm::DatabaseConnection,
        raw: [u8; 32],
        user_id: i64,
    ) -> Result<bool, error::Code> {
        let token = entities::refresh_token::Entity::find()
            .filter(entities::refresh_token::Column::UserId.eq(user_id))
            .one(db)
            .await?;

        if token.is_none() {
            return Ok(false);
        }
        let token = token.unwrap();

        let hash = hex::encode(Sha256::digest(hex::encode(raw).as_bytes()));

        Ok(hash == token.hash)
    }
}
