use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::{entity::prelude::*, sea_query::value::prelude::rust_decimal};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub work_order_number: String,
    pub work_instruction_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub product_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub priority: String, // 'low', 'medium', 'high', 'urgent'
    pub status: String, // 'pending', 'approved', 'in_progress', 'completed', 'cancelled'
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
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
        belongs_to = "super::users::Entity",
        from = "Column::AssignedTo",
        to = "super::users::Column::Id"
    )]
    AssignedUser,
    #[sea_orm(
        belongs_to = "super::work_instructions::Entity",
        from = "Column::WorkInstructionId",
        to = "super::work_instructions::Column::Id"
    )]
    WorkInstruction,
    #[sea_orm(
        belongs_to = "super::work_centers::Entity",
        from = "Column::WorkCenterId",
        to = "super::work_centers::Column::Id"
    )]
    WorkCenter,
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

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AssignedUser.def()
    }
}

impl Related<super::work_instructions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkInstruction.def()
    }
}

impl Related<super::work_centers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkCenter.def()
    }
}

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateWorkOrder {
    pub work_order_number: String,
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub priority: String,
    pub status: String,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateWorkOrder {
    pub work_order_number: Option<String>,
    pub asset_id: Option<i32>,
    pub quantity: Option<rust_decimal::Decimal>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}
