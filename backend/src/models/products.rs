use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "products")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub product_code: String,
    pub category: Option<String>,
    pub status: ProductStatus,
    pub created_by: Option<i32>,
    pub modified_by: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::CreatedBy",
        to = "super::users::Column::Id"
    )]
    CreatedByUser,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::ModifiedBy",
        to = "super::users::Column::Id"
    )]
    ModifiedByUser,
    #[sea_orm(has_many = "super::assets::Entity")]
    Assets,
    #[sea_orm(has_many = "super::work_orders::Entity")]
    WorkOrders,
    #[sea_orm(has_many = "super::manufacturing_orders::Entity")]
    ManufacturingOrders,
    #[sea_orm(has_many = "super::purchase_order_items::Entity")]
    PurchaseOrderItems,
    #[sea_orm(has_many = "super::xboms::Entity")]
    Xboms,
    #[sea_orm(has_many = "super::work_instructions::Entity")]
    WorkInstructions,
    #[sea_orm(has_many = "super::quality_control_records::Entity")]
    QualityControlRecords,
}

impl Linked for Entity {
    type FromEntity = Entity;
    type ToEntity = super::users::Entity;

    fn link(&self) -> Vec<RelationDef> {
        match self {
            _ => vec![Relation::CreatedByUser.def()]
        }
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Assets.def()
    }
}

impl Related<super::work_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkOrders.def()
    }
}

impl Related<super::manufacturing_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ManufacturingOrders.def()
    }
}

impl Related<super::purchase_order_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PurchaseOrderItems.def()
    }
}

impl Related<super::xboms::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Xboms.def()
    }
}

impl Related<super::work_instructions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkInstructions.def()
    }
}

impl Related<super::quality_control_records::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QualityControlRecords.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateProduct {
    pub name: String,
    pub description: Option<String>,
    pub product_code: String,
    pub category: Option<String>,
    pub status: ProductStatus,
    pub created_by: Option<i32>,
    pub modified_by: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateProduct {
    pub name: Option<String>,
    pub description: Option<String>,
    pub product_code: Option<String>,
    pub category: Option<String>,
    pub status: Option<ProductStatus>,
    pub created_by: Option<i32>,
    pub modified_by: Option<i32>,
}

// ========================================
// String enum (3 values)
// ========================================

/// Represents the status of a product.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "product_status_type")]
pub enum ProductStatus {
    #[sea_orm(string_value = "active")]
    Active,
    #[sea_orm(string_value = "inactive")]
    Inactive,
    #[sea_orm(string_value = "discontinued")]
    Discontinued,
}

impl std::fmt::Display for ProductStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProductStatus::Active => write!(f, "active"),
            ProductStatus::Inactive => write!(f, "inactive"),
            ProductStatus::Discontinued => write!(f, "discontinued"),
        }
    }
}

impl std::str::FromStr for ProductStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "active" => Ok(ProductStatus::Active),
            "inactive" => Ok(ProductStatus::Inactive),
            "discontinued" => Ok(ProductStatus::Discontinued),
            _ => Err(()),
        }
    }
}
