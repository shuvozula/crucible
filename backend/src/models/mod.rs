use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProductionData {
    pub id: Uuid,
    pub product_name: String,
    pub quantity: i32,
    pub timestamp: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QualityData {
    pub id: Uuid,
    pub product_id: Uuid,
    pub inspection_result: String,
    pub timestamp: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaintenanceData {
    pub id: Uuid,
    pub equipment_name: String,
    pub maintenance_type: String,
    pub scheduled_date: chrono::NaiveDateTime,
    pub completed: bool,
}