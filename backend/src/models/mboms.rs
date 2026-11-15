use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "mboms")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub version: String,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: String, // 'active', 'inactive', 'draft'
    pub created_by: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::assets::Entity",
        from = "Column::AssetId",
        to = "super::assets::Column::Id"
    )]
    Asset,
    #[sea_orm(
        belongs_to = "super::products::Entity",
        from = "Column::ProductId",
        to = "super::products::Column::Id"
    )]
    Product,
    #[sea_orm(has_many = "super::mbom_items::Entity")]
    MbomItems,
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::mbom_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::MbomItems.def()
    }
}

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateMbom {
    pub asset_id: Option<i32>,
    pub version: String,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: String,
    pub created_by: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateMbom {
    pub asset_id: Option<i32>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: Option<String>,
    pub created_by: Option<i32>,
}
