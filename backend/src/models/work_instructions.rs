use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_instructions")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub version: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub status: String, // 'draft', 'approved', 'active', 'obsolete'
    pub created_by: Option<i32>,
    pub approved_by: Option<i32>,
    pub approved_at: Option<NaiveDateTime>,
    pub effective_date: Option<chrono::NaiveDate>,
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
    #[sea_orm(has_many = "super::work_instruction_steps::Entity")]
    WorkInstructionSteps,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::CreatedBy",
        to = "super::users::Column::Id"
    )]
    CreatedByUser,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::ApprovedBy",
        to = "super::users::Column::Id"
    )]
    ApprovedByUser,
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

impl Related<super::work_instruction_steps::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkInstructionSteps.def()
    }
}

// Handled multiple relationships to the same Entity (Users) via a custom implementation block
impl Linked for Entity {
    type FromEntity = Entity;
    type ToEntity = super::users::Entity;

    fn link(&self) -> Vec<RelationDef> {
        match self {
            _ => vec![Relation::CreatedByUser.def()],
        }
    }
}

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateWorkInstruction {
    pub asset_id: Option<i32>,
    pub version: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub status: String,
    pub created_by: Option<i32>,
    pub approved_by: Option<i32>,
    pub effective_date: Option<chrono::NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateWorkInstruction {
    pub asset_id: Option<i32>,
    pub version: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub status: Option<String>,
    pub created_by: Option<i32>,
    pub approved_by: Option<i32>,
    pub approved_at: Option<NaiveDateTime>,
    pub effective_date: Option<chrono::NaiveDate>,
}
