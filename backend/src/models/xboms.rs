use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "xboms")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub version: String,
    pub name: String,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: XbomStatus,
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
    #[sea_orm(has_many = "super::xbom_items::Entity")]
    XbomItems,
    #[sea_orm(
        belongs_to = "super::products::Entity",
        from = "Column::ProductId",
        to = "super::products::Column::Id"
    )]
    Product,
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::xbom_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::XbomItems.def()
    }
}

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateXbom {
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub version: String,
    pub name: String,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: XbomStatus,
    pub created_by: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateXbom {
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub version: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: Option<XbomStatus>,
    pub created_by: Option<i32>,
}

// ========================================
// XbomStatus enum (3 values)
// ========================================

/// Represents the status of a manufacturing bill of materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "xbom_status_type")]
pub enum XbomStatus {
    #[sea_orm(string_value = "draft")]
    Draft,
    #[sea_orm(string_value = "approved")]
    Approved,
    #[sea_orm(string_value = "active")]
    Active,
}

impl std::fmt::Display for XbomStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            XbomStatus::Draft => write!(f, "draft"),
            XbomStatus::Approved => write!(f, "approved"),
            XbomStatus::Active => write!(f, "active"),
        }
    }
}

impl std::str::FromStr for XbomStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "draft" => Ok(XbomStatus::Draft),
            "approved" => Ok(XbomStatus::Approved),
            "active" => Ok(XbomStatus::Active),
            _ => Err(()),
        }
    }
}

/// Display label for dropdowns. The `key` sent alongside it stays the DB
/// spelling, because `FromStr` above only accepts that.
impl XbomStatus {
    pub fn label(&self) -> &'static str {
        match self {
            XbomStatus::Draft => "Draft",
            XbomStatus::Approved => "Approved",
            XbomStatus::Active => "Active",
        }
    }
}
