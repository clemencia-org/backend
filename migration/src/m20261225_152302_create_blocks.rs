use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261225_152302_create_blocks"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Blocks::Table)
                    .col(
                        ColumnDef::new(Blocks::Id)
                            .big_integer()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Blocks::ItemId).big_integer().not_null())
                    .col(ColumnDef::new(Blocks::Title).string().null())
                    .col(ColumnDef::new(Blocks::Body).string().null())
                    .col(ColumnDef::new(Blocks::Image).string().null())
                    .col(ColumnDef::new(Blocks::Audio).string().null())
                    .col(ColumnDef::new(Blocks::Answer).string().null())
                    .col(
                        ColumnDef::new(Blocks::Pool)
                            .array(ColumnType::String(StringLen::None))
                            .null(),
                    )
                    .col(ColumnDef::new(Blocks::Input).boolean().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .from(Blocks::Table, Blocks::ItemId)
                            .to(CourseItems::Table, CourseItems::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Blocks::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Blocks {
    Table,
    Id,
    ItemId,
    Title,
    Body,
    Image,
    Audio,
    Answer,
    Pool,
    Input,
}

#[derive(DeriveIden)]
enum CourseItems {
    Table,
    Id,
}
