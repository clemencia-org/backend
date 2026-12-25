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
        pub role: i16,
        pub courses: Vec<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
