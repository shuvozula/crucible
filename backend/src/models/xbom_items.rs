use serde::{Deserialize, Serialize};
use sea_orm::{entity::prelude::*, sea_query::value::prelude::rust_decimal};

// ========================================
// BOMLevel enum (3 levels)
// ========================================

/// Represents the hierarchical level of a component within a BOM tree.
/// Simplified to 3 levels: FinalProduct, SubAssembly, Part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "bom_level_type")]
pub enum BOMLevel {
    #[sea_orm(string_value = "final_product")]
    FinalProduct,
    #[sea_orm(string_value = "sub_assembly")]
    SubAssembly,
    #[sea_orm(string_value = "part")]
    Part,
}

impl BOMLevel {
    /// Human-readable label for UI.
    pub fn label(&self) -> &'static str {
        match self {
            BOMLevel::FinalProduct => "Final Product",
            BOMLevel::SubAssembly => "Sub-Assembly",
            BOMLevel::Part => "Part",
        }
    }
}

impl std::str::FromStr for BOMLevel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "final_product" => Ok(BOMLevel::FinalProduct),
            "sub_assembly" => Ok(BOMLevel::SubAssembly),
            "part" => Ok(BOMLevel::Part),
            _ => Err(format!("Invalid BOMLevel: {s}")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "xbom_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub xbom_id: i32,
    pub component_asset_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub unit_of_measure_id: Option<i32>,
    pub bom_level: BOMLevel,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
    pub reference_designator_id: Option<i32>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::xboms::Entity",
        from = "Column::XbomId",
        to = "super::xboms::Column::Id"
    )]
    Xbom,
    #[sea_orm(
        belongs_to = "super::assets::Entity",
        from = "Column::ComponentAssetId",
        to = "super::assets::Column::Id"
    )]
    ComponentAsset,
    #[sea_orm(
        belongs_to = "super::unit_of_measures::Entity",
        from = "Column::UnitOfMeasureId",
        to = "super::unit_of_measures::Column::Id"
    )]
    UnitOfMeasure,
    #[sea_orm(
        belongs_to = "super::reference_designators::Entity",
        from = "Column::ReferenceDesignatorId",
        to = "super::reference_designators::Column::Id"
    )]
    ReferenceDesignator,
}

impl Related<super::xboms::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Xbom.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ComponentAsset.def()
    }
}

impl Related<super::unit_of_measures::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UnitOfMeasure.def()
    }
}

impl Related<super::reference_designators::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ReferenceDesignator.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateXbomItem {
    pub xbom_id: i32,
    pub component_asset_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub unit_of_measure_id: Option<i32>,
    pub bom_level: BOMLevel,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
    pub reference_designator_id: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateXbomItem {
    pub xbom_id: Option<i32>,
    pub component_asset_id: Option<i32>,
    pub quantity: Option<f64>,
    pub unit_of_measure_id: Option<i32>,
    pub bom_level: Option<BOMLevel>,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
    pub reference_designator_id: Option<i32>,
}
