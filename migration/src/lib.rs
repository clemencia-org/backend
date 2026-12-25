pub use sea_orm_migration::prelude::*;

mod m20261224_072326_create_users;
mod m20261224_072341_create_refresh_tokens;
mod m20261225_090457_create_courses;
mod m20261225_090500_create_enrollment;
mod m20261225_152254_create_course_items;
mod m20261225_152302_create_blocks;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261224_072326_create_users::Migration),
            Box::new(m20261224_072341_create_refresh_tokens::Migration),
            Box::new(m20261225_090457_create_courses::Migration),
            Box::new(m20261225_090500_create_enrollment::Migration),
            Box::new(m20261225_152254_create_course_items::Migration),
            Box::new(m20261225_152302_create_blocks::Migration),
        ]
    }
}
