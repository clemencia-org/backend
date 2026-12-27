use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261225_152254_create_course_items"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(CourseItems::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(CourseItems::Id)
                            .big_integer()
                            .not_null()
                            .primary_key()
                            .auto_increment(),
                    )
                    .col(ColumnDef::new(CourseItems::Kind).small_integer().not_null())
                    .col(
                        ColumnDef::new(CourseItems::CourseId)
                            .big_integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(CourseItems::Title).string().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .from(CourseItems::Table, CourseItems::CourseId)
                            .to(Courses::Table, Courses::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(CourseItems::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum CourseItems {
    Table,
    Id,
    Kind,
    CourseId,
    Title,
}

#[derive(DeriveIden)]
enum Courses {
    Table,
    Id,
}
