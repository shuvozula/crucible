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
    /// Center the step is performed in; `None` until routed.
    pub work_center_id: Option<i32>,
    /// Exact bench the step is pinned to where the center's machinery is the
    /// constraint; `None` = any station in the center can run it.
    pub work_station_id: Option<i32>,
    /// Child step (`1.1`) run before its parent hands off; `None` = top level.
    pub parent_step_id: Option<i32>,
    /// 0 for the step itself, 1+ for its children. Children share the parent's
    /// `step_number` — a text sort key would order "10" before "2".
    pub sub_number: i32,
    /// Authored handoff target — free text (bin, bench, center or "Complete");
    /// required by the step-create API (m20261226_043).
    pub deliver_to_location: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::step_tools::Entity")]
    StepTools,
}

impl Related<super::step_tools::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::StepTools.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}