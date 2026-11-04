use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::{entity::prelude::*, sea_query::value::prelude::rust_decimal};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_instruction_steps")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub work_instruction_id: i32,
    pub step_number: i32,
    pub description: String,
    pub required_tools: Option<String>,
    pub safety_precautions: Option<String>,
    pub quality_checkpoints: Option<String>,
    pub estimated_time: Option<rust_decimal::Decimal>, // in minutes
    pub sequence_number: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::work_instructions::Entity",
        from = "Column::WorkInstructionId",
        to = "super::work_instructions::Column::Id"
    )]
    WorkInstruction,
}

impl Related<super::work_instructions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkInstruction.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateWorkInstructionStep {
    pub work_instruction_id: i32,
    pub step_number: i32,
    pub description: String,
    pub required_tools: Option<String>,
    pub safety_precautions: Option<String>,
    pub quality_checkpoints: Option<String>,
    pub estimated_time: Option<rust_decimal::Decimal>,
    pub sequence_number: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateWorkInstructionStep {
    pub work_instruction_id: Option<i32>,
    pub step_number: Option<i32>,
    pub description: Option<String>,
    pub required_tools: Option<String>,
    pub safety_precautions: Option<String>,
    pub quality_checkpoints: Option<String>,
    pub estimated_time: Option<f64>,
    pub sequence_number: Option<i32>,
}
