use crate::{entities, error, models::course_item::CourseItem};
use axum::response::IntoResponse;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;
use strum::IntoEnumIterator;

#[derive(Debug, Clone, Serialize, strum::EnumIter, strum::Display)]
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
            x if x == Language::Arabic as i16 => Ok(Language::Arabic),
            x if x == Language::French as i16 => Ok(Language::French),
            x if x == Language::German as i16 => Ok(Language::German),
            x if x == Language::Italian as i16 => Ok(Language::Italian),
            x if x == Language::Portuguese as i16 => Ok(Language::Portuguese),
            x if x == Language::Chinese as i16 => Ok(Language::Chinese),
            x if x == Language::Japanese as i16 => Ok(Language::Japanese),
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
        let mut vec = Vec::new();

        for language in Language::iter() {
            vec.push(Self::new(
                &format!("spanish-{}", language.to_string().to_lowercase()),
                language,
                Language::Spanish,
            ));
        }

        vec
    }

    pub fn new(slug: &String, to: Language, from: Language) -> Self {
        Self {
            id: 0,
            slug: slug.to_string(),
            from,
            to,
        }
    }

    pub async fn find_by_from_to(
        db: &sea_orm::DatabaseConnection,
        from: &Language,
        to: &Language,
    ) -> Result<Self, error::Code> {
        Ok(Self::find_in_db(
            db,
            format!(
                "{}-{}",
                to.to_string().to_lowercase(),
                from.to_string().to_lowercase()
            ),
        )
        .await?)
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

    pub async fn get_items(
        &self,
        db: &sea_orm::DatabaseConnection,
    ) -> Result<Vec<CourseItem>, error::Code> {
        Ok(CourseItem::try_from_vec(
            db,
            entities::course_item::Entity::find()
                .filter(entities::course_item::Column::CourseId.eq(self.id))
                .all(db)
                .await?,
        )
        .await?)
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
            .inspect_err(|e| tracing::error!("Inserting course failed: {e}"))?;

        Ok(inserted.try_into()?)
    }
}
