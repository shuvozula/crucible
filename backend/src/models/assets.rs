use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::{entity::prelude::*, sea_query::value::prelude::rust_decimal};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "assets")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub asset_code: String,
    pub name: String,
    pub product_id: Option<i32>,
    pub description: Option<String>,
    pub category: Option<String>,
    /// Equipment tag: shop equipment (CNCs, welders, test rigs) is tagged on a
    /// lifecycle category rather than being a category of its own (fix 2026-12-18).
    pub is_equipment: bool,
    pub unit_of_measure_id: i32,
    pub weight: Option<rust_decimal::Decimal>,
    pub dimensions: Option<String>,
    pub status: AssetStatus,
    pub procurement_type: ProcurementType,
    pub vendor_id: Option<i32>,
    pub version_id: Option<i32>,
    /// CAD drawing binary uploaded via the Add-Asset wizard (Make flow).
    /// Skipped during serialization so list/detail responses never carry the
    /// blob; fetch it from GET /api/assets/{id}/drawing instead.
    #[serde(skip_serializing)]
    pub cad_drawing: Option<Vec<u8>>,
    /// Original file name of the CAD drawing (for downloads and the UI).
    pub cad_drawing_filename: Option<String>,
    /// Purchased item cost captured in the Buy flow.
    pub unit_cost: Option<rust_decimal::Decimal>,
    /// Vendor product link pasted back into the wizard (Buy flow).
    pub product_url: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::xboms::Entity")]
    Xboms,
    #[sea_orm(has_many = "super::work_orders::Entity")]
    WorkOrders,
    #[sea_orm(
        belongs_to = "super::products::Entity",
        from = "Column::ProductId",
        to = "super::products::Column::Id"
    )]
    Product,
    #[sea_orm(
        belongs_to = "super::unit_of_measures::Entity",
        from = "Column::UnitOfMeasureId",
        to = "super::unit_of_measures::Column::Id"
    )]
    UnitOfMeasure,
    #[sea_orm(
        belongs_to = "super::vendors::Entity",
        from = "Column::VendorId",
        to = "super::vendors::Column::Id"
    )]
    Vendor,
    #[sea_orm(
        belongs_to = "super::asset_versions::Entity",
        from = "Column::VersionId",
        to = "super::asset_versions::Column::Id"
    )]
    AssetVersion,
}

impl Related<super::xboms::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Xboms.def()
    }
}

impl Related<super::work_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkOrders.def()
    }
}

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl Related<super::unit_of_measures::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UnitOfMeasure.def()
    }
}

impl Related<super::vendors::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Vendor.def()
    }
}

impl Related<super::asset_versions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AssetVersion.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateAsset {
    pub asset_code: String,
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub unit_of_measure_id: i32,
    pub weight: Option<rust_decimal::Decimal>,
    pub dimensions: Option<String>,
    pub status: AssetStatus,
    pub procurement_type: ProcurementType,
    pub vendor_id: Option<i32>,
    pub version_id: Option<i32>,
    pub cad_drawing: Option<Vec<u8>>,
    pub cad_drawing_filename: Option<String>,
    pub unit_cost: Option<rust_decimal::Decimal>,
    pub product_url: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateAsset {
    pub asset_code: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub unit_of_measure_id: Option<i32>,
    pub weight: Option<rust_decimal::Decimal>,
    pub dimensions: Option<String>,
    pub status: Option<AssetStatus>,
    pub procurement_type: Option<ProcurementType>,
    pub vendor_id: Option<i32>,
    pub version_id: Option<i32>,
    pub cad_drawing: Option<Vec<u8>>,
    pub cad_drawing_filename: Option<String>,
    pub unit_cost: Option<rust_decimal::Decimal>,
    pub product_url: Option<String>,
}

// ========================================
// AssetStatus enum (14 manufacturing statuses)
// ========================================

/// Represents the lifecycle status of an asset in a manufacturing environment.
/// These statuses track an asset from design through completion (or obsolescence).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[serde(rename_all = "snake_case")]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "asset_status_type")]
pub enum AssetStatus {
    #[sea_orm(string_value = "design_draft")]
    DesignDraft,
    #[sea_orm(string_value = "design_under_review")]
    DesignUnderReview,
    #[sea_orm(string_value = "released_as_prototype")]
    ReleasedAsPrototype,
    #[sea_orm(string_value = "released_to_production")]
    ReleasedToProduction,
    #[sea_orm(string_value = "obsolete_design")]
    ObsoleteDesign,
    #[sea_orm(string_value = "planned_scheduled")]
    PlannedScheduled,
    #[sea_orm(string_value = "kitted_allocated")]
    KittedAllocated,
    #[sea_orm(string_value = "serialized_for_pre_production")]
    SerializedForPreProduction,
    #[sea_orm(string_value = "queued_for_production")]
    QueuedForProduction,
    #[sea_orm(string_value = "work_in_progress")]
    WorkInProgress,
    #[sea_orm(string_value = "non_conformance")]
    NonConformance,
    #[sea_orm(string_value = "rework")]
    Rework,
    #[sea_orm(string_value = "quality_tests")]
    QualityTests,
    #[sea_orm(string_value = "completed")]
    Completed,
}

impl std::fmt::Display for AssetStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            AssetStatus::DesignDraft => "design_draft",
            AssetStatus::DesignUnderReview => "design_under_review",
            AssetStatus::ReleasedAsPrototype => "released_as_prototype",
            AssetStatus::ReleasedToProduction => "released_to_production",
            AssetStatus::ObsoleteDesign => "obsolete_design",
            AssetStatus::PlannedScheduled => "planned_scheduled",
            AssetStatus::KittedAllocated => "kitted_allocated",
            AssetStatus::SerializedForPreProduction => "serialized_for_pre_production",
            AssetStatus::QueuedForProduction => "queued_for_production",
            AssetStatus::WorkInProgress => "work_in_progress",
            AssetStatus::NonConformance => "non_conformance",
            AssetStatus::Rework => "rework",
            AssetStatus::QualityTests => "quality_tests",
            AssetStatus::Completed => "completed",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for AssetStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "design_draft" => Ok(AssetStatus::DesignDraft),
            "design_under_review" => Ok(AssetStatus::DesignUnderReview),
            "released_as_prototype" => Ok(AssetStatus::ReleasedAsPrototype),
            "released_to_production" => Ok(AssetStatus::ReleasedToProduction),
            "obsolete_design" => Ok(AssetStatus::ObsoleteDesign),
            "planned_scheduled" => Ok(AssetStatus::PlannedScheduled),
            "kitted_allocated" => Ok(AssetStatus::KittedAllocated),
            "serialized_for_pre_production" => Ok(AssetStatus::SerializedForPreProduction),
            "queued_for_production" => Ok(AssetStatus::QueuedForProduction),
            "work_in_progress" => Ok(AssetStatus::WorkInProgress),
            "non_conformance" => Ok(AssetStatus::NonConformance),
            "rework" => Ok(AssetStatus::Rework),
            "quality_tests" => Ok(AssetStatus::QualityTests),
            "completed" => Ok(AssetStatus::Completed),
            _ => Err(()),
        }
    }
}

// ========================================
// ProcurementType enum (3 types)
// ========================================

/// Represents how an asset is procured in the manufacturing process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[serde(rename_all = "snake_case")]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "procurement_type_enum")]
pub enum ProcurementType {
    #[sea_orm(string_value = "buy")]
    Buy,
    #[sea_orm(string_value = "make")]
    Make,
    #[sea_orm(string_value = "outsource")]
    Outsource,
}

impl std::fmt::Display for ProcurementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ProcurementType::Buy => "buy",
            ProcurementType::Make => "make",
            ProcurementType::Outsource => "outsource",
        };
        write!(f, "{s}")
    }
}

impl ProcurementType {
    /// Parse a snake_case string into ProcurementType.
    pub fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "buy" => Ok(ProcurementType::Buy),
            "make" => Ok(ProcurementType::Make),
            "outsource" => Ok(ProcurementType::Outsource),
            _ => Err(()),
        }
    }

    /// Human-readable label for UI.
    pub fn label(&self) -> &'static str {
        match self {
            ProcurementType::Buy => "Buy (Off-the-shelf)",
            ProcurementType::Make => "Make (In-house)",
            ProcurementType::Outsource => "Outsource (Contract Manufacturer)",
        }
    }
}

/// Returns all 3 asset categories as (key, label) pairs. Shop equipment is an
/// `is_equipment` tag on these categories, not a fourth category (fix 2026-12-18).
pub fn categories() -> Vec<(String, String)> {
    [
        ("part_design", "Part Design"),
        ("order_serialization", "Order and Serialization"),
        ("production", "Production"),
    ]
    .iter()
    .map(|&(k, l)| (k.to_string(), l.to_string()))
    .collect()
}

/// Status keys grouped by category key.
fn statuses_by_category() -> Vec<(String, Vec<String>)> {
    [
        ("part_design".to_string(), vec![
            "design_draft".to_string(),
            "design_under_review".to_string(),
            "released_as_prototype".to_string(),
            "released_to_production".to_string(),
            "obsolete_design".to_string(),
        ]),
        ("order_serialization".to_string(), vec![
            "planned_scheduled".to_string(),
            "kitted_allocated".to_string(),
            "serialized_for_pre_production".to_string(),
        ]),
        ("production".to_string(), vec![
            "queued_for_production".to_string(),
            "work_in_progress".to_string(),
            "non_conformance".to_string(),
            "rework".to_string(),
            "quality_tests".to_string(),
            "completed".to_string(),
        ]),
    ]
    .to_vec()
}

/// Returns all 14 valid statuses as (key, label) pairs for the frontend dropdown.
pub fn all_statuses() -> Vec<(String, String)> {
    [
        ("design_draft", "Design Draft"),
        ("design_under_review", "Design Under Review"),
        ("released_as_prototype", "Released As Prototype"),
        ("released_to_production", "Released To Production"),
        ("obsolete_design", "Obsolete Design"),
        ("planned_scheduled", "Planned Scheduled"),
        ("kitted_allocated", "Kitted Allocated"),
        ("serialized_for_pre_production", "Serialized For Pre-Production"),
        ("queued_for_production", "Queued For Production"),
        ("work_in_progress", "Work In Progress"),
        ("non_conformance", "Non-Conformance"),
        ("rework", "Rework"),
        ("quality_tests", "Quality Tests"),
        ("completed", "Completed"),
    ]
    .iter()
    .map(|&(k, l)| (k.to_string(), l.to_string()))
    .collect()
}

/// Returns statuses scoped to the given category key.
/// When category is empty or unrecognized, returns all statuses (backward compatible).
pub fn statuses_for_category(category: &str) -> Vec<(String, String)> {
    if category.is_empty() {
        return all_statuses();
    }
    let keys: Vec<String> = statuses_by_category()
        .into_iter()
        .find(|(cat, _)| cat == category)
        .map(|(_, ss)| ss)
        .unwrap_or_else(|| all_statuses().iter().map(|(k, _)| k.clone()).collect());
    all_statuses()
        .into_iter()
        .filter(|(k, _)| keys.contains(k))
        .collect()
}

/// Convert a raw status string (e.g. "design_under_review") to its display label ("Design Under Review").
/// Handles empty strings by defaulting to "Design Draft".
/// Falls back to the raw string if it doesn't match any known status.
pub fn status_label(raw: &str) -> String {
    if raw.is_empty() {
        return "Design Draft".to_string();
    }
    all_statuses()
        .into_iter()
        .find(|(k, _)| k == raw)
        .map(|(_, l)| l)
        .unwrap_or_else(|| raw.to_string())
}

/// Short bubble label for a status key (user-directed map; keys not listed
/// fall back to the first word of the display label).
pub fn status_short(raw: &str) -> String {
    let mapped = match raw {
        "design_draft" => "Design",
        "design_under_review" => "In Review",
        "released_as_prototype" => "Prototype",
        "released_to_production" => "Released",
        "planned_scheduled" => "Planned",
        "kitted_allocated" => "Kitted",
        _ => "",
    };
    if !mapped.is_empty() {
        return mapped.to_string();
    }
    status_label(raw).split(' ').next().unwrap_or("").to_string()
}

/// Short bubble label for a category key (user-directed map; keys not listed
/// fall back to the first word of the display label).
pub fn category_short(raw: &str) -> String {
    let mapped = match raw {
        "part_design" => "Design",
        "order_serialization" => "Serialization",
        _ => "",
    };
    if !mapped.is_empty() {
        return mapped.to_string();
    }
    let label = categories()
        .into_iter()
        .find(|(k, _)| k == raw)
        .map(|(_, l)| l)
        .unwrap_or_else(|| raw.to_string());
    label.split(' ').next().unwrap_or("").to_string()
}

