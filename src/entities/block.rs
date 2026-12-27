use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, Eq, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "blocks")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,

    pub item_id: i64,

    pub title: Option<String>,
    pub body: Option<String>,
    pub image: Option<String>,
    pub audio: Option<String>,
    pub answer: Option<String>,
    pub pool: Option<Vec<String>>,
    pub input: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::course_item::Entity",
        from = "Column::ItemId",
        to = "super::course_item::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    CourseItem,
}

impl ActiveModelBehavior for ActiveModel {}
