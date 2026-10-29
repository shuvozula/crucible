use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct WorkInstructionStep {
    pub id: i32,
    pub work_instruction_id: i32,
    pub step_number: i32,
    pub description: String,
    pub required_tools: Option<String>,
    pub safety_precautions: Option<String>,
    pub quality_checkpoints: Option<String>,
    pub estimated_time: Option<f64>, // in minutes
    pub sequence_number: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateWorkInstructionStep {
    pub work_instruction_id: i32,
    pub step_number: i32,
    pub description: String,
    pub required_tools: Option<String>,
    pub safety_precautions: Option<String>,
    pub quality_checkpoints: Option<String>,
    pub estimated_time: Option<f64>,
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