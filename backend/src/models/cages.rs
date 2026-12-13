use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// A physical storage cage — a location in the shop, not a stock count. The
/// catalog the Edit-Lot dropdown draws its cage lots from.
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "cages")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    /// Shelf label, unique across cages (`uq_cages_code`) — e.g. `CAGE-A1`.
    pub code: String,
    pub name: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
