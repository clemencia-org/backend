use crate::{entities, error};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, TransactionTrait};
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Serialize)]
pub struct RefreshToken {
    pub id: i64,
    pub user_id: i64,
    pub hash: String,
    pub expires: chrono::DateTime<chrono::Utc>,
    pub valid_time: i32,
}

pub enum RotateExpiry {
    Auto,
    Days(i32),
}

impl From<entities::refresh_token::Model> for RefreshToken {
    fn from(token: entities::refresh_token::Model) -> Self {
        Self {
            id: token.id,
            user_id: token.user_id,
            hash: token.hash,
            expires: token.expires.into(),
            valid_time: token.valid_time,
        }
    }
}

impl RefreshToken {
    pub async fn new(
        db: &sea_orm::DatabaseConnection,
        user_id: i64,
        expiry: i32,
    ) -> Result<[u8; 32], error::Code> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes)?;

        let active = entities::refresh_token::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            user_id: sea_orm::Set(user_id),
            hash: sea_orm::Set(hex::encode(Sha256::digest(hex::encode(bytes).as_bytes()))),
            expires: sea_orm::Set(
                (chrono::Utc::now() + chrono::TimeDelta::days(expiry.into())).into(),
            ),
            valid_time: sea_orm::Set(expiry),
        };

        active
            .insert(db)
            .await
            .inspect_err(|e| tracing::error!("Inserting refresh token failed: {e}"))?;

        Ok(bytes)
    }

    pub async fn rotate(
        db: &sea_orm::DatabaseConnection,
        user_id: i64,
        expiry: RotateExpiry,
        old: [u8; 32],
    ) -> Result<([u8; 32], i32), error::Code> {
        let old_hash = hex::encode(Sha256::digest(hex::encode(old).as_bytes()));
        let now: sea_orm::entity::prelude::DateTimeWithTimeZone = chrono::Utc::now().into();

        let txn = db.begin().await?;

        let Some(old_token) = entities::refresh_token::Entity::find()
            .filter(entities::refresh_token::Column::Hash.eq(old_hash))
            .one(&txn)
            .await?
        else {
            return Err(error::Code::InvalidRefreshToken);
        };

        if old_token.user_id != user_id || old_token.expires <= now {
            return Err(error::Code::InvalidRefreshToken);
        }

        let expiry = match expiry {
            RotateExpiry::Auto => old_token.valid_time,
            RotateExpiry::Days(n) => n,
        };

        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes)?;

        let new_hash = hex::encode(Sha256::digest(hex::encode(bytes).as_bytes()));
        let new_expires: sea_orm::entity::prelude::DateTimeWithTimeZone =
            (chrono::Utc::now() + chrono::TimeDelta::days(expiry.into())).into();

        let mut active: entities::refresh_token::ActiveModel = old_token.into();
        active.hash = sea_orm::Set(new_hash);
        active.expires = sea_orm::Set(new_expires);

        active
            .update(&txn)
            .await
            .inspect_err(|e| tracing::error!("Updating refresh token failed: {e}"))?;

        txn.commit().await?;
        Ok((bytes, expiry))
    }

    pub async fn delete(
        db: &sea_orm::DatabaseConnection,
        raw: [u8; 32],
        user_id: i64,
        now: sea_orm::entity::prelude::DateTimeWithTimeZone,
    ) -> Result<(), error::Code> {
        let hash = hex::encode(Sha256::digest(hex::encode(raw).as_bytes()));

        let token = entities::refresh_token::Entity::find()
            .filter(entities::refresh_token::Column::Hash.eq(hash))
            .filter(entities::refresh_token::Column::UserId.eq(user_id))
            .filter(entities::refresh_token::Column::Expires.gt(now))
            .one(db)
            .await?;

        let Some(token) = token else {
            return Err(error::Code::InvalidRefreshToken);
        };

        let active = entities::refresh_token::ActiveModel {
            id: sea_orm::Set(token.id),
            user_id: sea_orm::Set(user_id),
            hash: sea_orm::Set(token.hash),
            expires: sea_orm::Set(token.expires),
            valid_time: sea_orm::Set(token.valid_time),
        };

        active
            .delete(db)
            .await
            .inspect_err(|e| tracing::error!("Removing refresh token failed: {e}"))?;

        Ok(())
    }

    pub async fn verify(
        db: &sea_orm::DatabaseConnection,
        raw: [u8; 32],
        user_id: i64,
        now: sea_orm::entity::prelude::DateTimeWithTimeZone,
    ) -> Result<bool, error::Code> {
        let hash = hex::encode(Sha256::digest(hex::encode(raw).as_bytes()));

        let token = entities::refresh_token::Entity::find()
            .filter(entities::refresh_token::Column::Hash.eq(hash))
            .filter(entities::refresh_token::Column::UserId.eq(user_id))
            .filter(entities::refresh_token::Column::Expires.gt(now))
            .one(db)
            .await?;

        Ok(token.is_some())
    }
}
