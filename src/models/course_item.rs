use crate::{entities, error, models::block::Block};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;

#[derive(Serialize, strum::EnumIter)]
pub enum Kind {
    Lesson,
    Exercise,
    Story,
}

#[derive(Serialize)]
pub struct CourseItem {
    pub id: i64,
    pub kind: Kind,
    #[serde(skip_serializing)]
    pub course_id: i64,
    pub blocks: Vec<Block>,
    pub title: String,
}

#[derive(Serialize)]
pub struct CourseItemResp {
    pub id: i64,
    pub kind: Kind,
    pub blocks: Vec<Block>,
    pub title: String,
}

impl TryFrom<i16> for Kind {
    type Error = error::Code;

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        match value {
            x if x == Self::Lesson as i16 => Ok(Self::Lesson),
            x if x == Self::Exercise as i16 => Ok(Self::Exercise),
            x if x == Self::Story as i16 => Ok(Self::Story),
            _ => Err(error::Code::InvalidCourseItemKind),
        }
    }
}

impl CourseItem {
    pub fn into_response(self) -> CourseItemResp {
        let course = self.course_id;
        let item = self.id;

        let blocks = self
            .blocks
            .into_iter()
            .map(|b| Block {
                id: b.id,
                title: b.title,
                body: b.body,
                image: b.image.map(|id| format!("/api/image/{course}/{item}/{id}")),
                audio: b.audio.map(|id| format!("/api/audio/{course}/{item}/{id}")),
                answer: b.answer,
                pool: b.pool,
                input: b.input,
            })
            .collect();

        CourseItemResp {
            id: self.id,
            kind: self.kind,
            blocks,
            title: self.title,
        }
    }

    async fn try_from_model(
        db: &sea_orm::DatabaseConnection,
        item: entities::course_item::Model,
    ) -> Result<Self, error::Code> {
        let blocks = entities::block::Entity::find()
            .filter(entities::block::Column::ItemId.eq(item.id))
            .all(db)
            .await?;

        Ok(Self {
            id: item.id,
            kind: item.kind.try_into()?,
            course_id: item.course_id,
            blocks: Block::from_vec(blocks)?,
            title: item.title,
        })
    }

    pub async fn try_from_vec(
        db: &sea_orm::DatabaseConnection,
        items: Vec<entities::course_item::Model>,
    ) -> Result<Vec<Self>, error::Code> {
        let mut v = Vec::with_capacity(items.len());

        for item in items {
            v.push(Self::try_from_model(db, item).await?);
        }

        Ok(v)
    }

    pub fn new(kind: Kind, course_id: i64) -> Self {
        Self {
            id: 0,
            kind,
            course_id,
            blocks: Vec::new(),
            title: String::new(),
        }
    }

    pub fn block(&mut self, block: Block) -> &mut Self {
        self.blocks.push(block);
        self
    }

    pub async fn find_in_db(
        db: &sea_orm::DatabaseConnection,
        id: i64,
    ) -> Result<Self, error::Code> {
        let item = entities::course_item::Entity::find()
            .filter(entities::course_item::Column::Id.eq(id))
            .one(db)
            .await?;

        match item {
            Some(model) => Ok(Self::try_from_model(db, model).await?),
            None => Err(error::Code::Unknown),
        }
    }

    pub async fn register_in_db(
        self,
        db: &sea_orm::DatabaseConnection,
    ) -> Result<Self, error::Code> {
        let active = entities::course_item::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            kind: sea_orm::Set(self.kind as i16),
            course_id: sea_orm::Set(self.course_id),
            title: sea_orm::Set(self.title),
        };

        let inserted = active
            .insert(db)
            .await
            .inspect_err(|e| tracing::error!("Inserting course item failed: {e}"))?;

        Ok(Self::try_from_model(db, inserted).await?)
    }
}
