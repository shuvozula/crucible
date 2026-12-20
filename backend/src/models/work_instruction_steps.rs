use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_instruction_steps")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub work_instruction_id: i32,
    pub step_number: i32,
    pub description: String,
    pub required_tools: Option<String>,
    pub safety_precautions: Option<String>,
    pub quality_checkpoints: Option<String>,
    pub estimated_time: Option<rust_decimal::Decimal>,
    pub sequence_number: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}