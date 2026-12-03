use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "reference_designators")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub designator_code: String,
    pub category: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateReferenceDesignator {
    pub designator_code: String,
    pub category: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateReferenceDesignator {
    pub designator_code: Option<String>,
    pub category: Option<String>,
}
