use sea_orm::entity::prelude::*;
use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "users")]
pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub username: String,
        pub name: Option<String>,
        pub surname: Option<String>,
        pub created_at: DateTimeWithTimeZone,
        pub email: String,
        #[serde(skip_serializing)]
        pub password: String,
        #[sea_orm(ignore)]
        pub languages: Vec<(u8, u8)>,
        pub role: i16,
        pub courses: Vec<i16>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
