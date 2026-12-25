use crate::{entities, error};
use axum::response::IntoResponse;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;
use tracing::debug;

#[derive(Debug, Clone, Serialize)]
pub enum Language {
    English,
    Spanish,
    Arabic,
    French,
    German,
    Italian,
    Portuguese,
    Chinese,
    Japanese,
}

#[derive(Clone, Serialize)]
pub struct Course {
    pub id: i64,
    pub slug: String,
    pub from: Language,
    pub to: Language,
}

impl TryInto<Language> for i16 {
    type Error = error::Code;

    fn try_into(self) -> Result<Language, Self::Error> {
        match self {
            x if x == Language::English as i16 => Ok(Language::English),
            x if x == Language::Spanish as i16 => Ok(Language::Spanish),
            _ => Err(error::Code::InvalidLanguage),
        }
    }
}

impl TryFrom<entities::course::Model> for Course {
    type Error = error::Code;

    fn try_from(course: entities::course::Model) -> Result<Self, Self::Error> {
        Ok(Self {
            id: course.id,
            slug: course.slug,
            from: course.from_language.try_into()?,
            to: course.to_language.try_into()?,
        })
    }
}

impl Into<axum::response::Response> for Course {
    fn into(self) -> axum::response::Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}

impl Course {
    pub fn get_defaults() -> Vec<Self> {
        // TODO: populate
        vec![Self::new(
            "spanish-english".to_string(),
            Language::Spanish,
            Language::English,
        )]
    }

    pub fn new(slug: String, to: Language, from: Language) -> Self {
        Self {
            id: 0,
            slug,
            from,
            to,
        }
    }

    pub async fn find_in_db(
        db: &sea_orm::DatabaseConnection,
        slug: String,
    ) -> Result<Self, error::Code> {
        let course = entities::course::Entity::find()
            .filter(entities::course::Column::Slug.eq(slug))
            .one(db)
            .await?;

        match course {
            Some(model) => Ok(model.try_into()?),
            None => Err(error::Code::CourseNotFound),
        }
    }

    pub async fn find_by_id(
        db: &sea_orm::DatabaseConnection,
        id: i64,
    ) -> Result<Self, error::Code> {
        let course = entities::course::Entity::find()
            .filter(entities::course::Column::Id.eq(id))
            .one(db)
            .await?;

        match course {
            Some(model) => Ok(model.try_into()?),
            None => Err(error::Code::CourseNotFound),
        }
    }

    pub async fn register_in_db(
        self,
        db: &sea_orm::DatabaseConnection,
    ) -> Result<Self, error::Code> {
        let active = entities::course::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            slug: sea_orm::Set(self.slug),
            from_language: sea_orm::Set(self.from as i16),
            to_language: sea_orm::Set(self.to as i16),
        };

        let inserted = active
            .insert(db)
            .await
            .inspect_err(|e| debug!("Inserting course failed: {e}"))?;

        Ok(inserted.try_into()?)
    }
}
