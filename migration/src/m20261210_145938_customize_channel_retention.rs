use sea_orm_migration::prelude::*;

#[allow(dead_code)]
#[derive(DeriveIden)]
pub enum Channels {
    Table,
    ChannelId,
    RetentionDays,
}

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261210_145938_customize_channel_retention"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Channels::Table)
                    .add_column(
                        ColumnDef::new(Channels::RetentionDays)
                            .integer()
                            .not_null()
                            .default(7),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Channels::Table)
                    .drop_column(Channels::RetentionDays)
                    .to_owned(),
            )
            .await
    }
}
