/// BOM item quantities are counts of discrete parts — integers end to end.
///
/// Every seeded quantity is a whole number, so the cast is lossless in
/// practice; any fractional row a user hand-entered rounds to the nearest
/// integer (Postgres rounds half away from zero on numeric → integer). The
/// rolled-up BOM cost multiplies these quantities, so keeping them integers
/// keeps the money figures exact.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE xbom_items ALTER COLUMN quantity TYPE INTEGER USING quantity::integer;",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE xbom_items ALTER COLUMN quantity TYPE DECIMAL(20, 10) USING quantity::numeric;",
        )
        .await?;
        Ok(())
    }
}
