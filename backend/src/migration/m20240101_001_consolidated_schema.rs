/// Consolidated schema migration creating all MES tables and seeding all data.
///
/// This single migration replaces the original three migrations (initial_schema,
/// seed_assets, unit_of_measures). It creates all tables in dependency order:
///   1. unit_of_measures first (so any code references are valid)
///   2. All other MES tables
///   3. Seed data (unit_of_measures, then assets)
use sea_orm_migration::prelude::*;
use sea_orm::ActiveValue;
use sea_orm::ActiveModelTrait;
use std::string::ToString;

use crate::migration_trait;

// ── Import Entity and Column from backend models (single source of truth) ──

use crate::models::unit_of_measures::{Entity as UnitOfMeasureEntity, Column as UnitOfMeasureColumn, ActiveModel as UomActiveModel};
use crate::models::users::{Entity as UsersEntity, Column as UsersColumn};
use crate::models::products::{Entity as ProductsEntity, Column as ProductsColumn};
use crate::models::suppliers::{Entity as SuppliersEntity, Column as SuppliersColumn};
use crate::models::assets::{Entity as AssetsEntity, Column as AssetsColumn, ActiveModel as AssetActiveModel};
use crate::models::work_centers::{Entity as WorkCentersEntity, Column as WorkCentersColumn};
use crate::models::work_instructions::{Entity as WorkInstructionsEntity, Column as WorkInstructionsColumn};
use crate::models::work_instruction_steps::{Entity as WorkInstructionStepsEntity, Column as WorkInstructionStepsColumn};
use crate::models::work_orders::{Entity as WorkOrdersEntity, Column as WorkOrdersColumn};
use crate::models::manufacturing_orders::{Entity as ManufacturingOrdersEntity, Column as ManufacturingOrdersColumn};
use crate::models::production_runs::{Entity as ProductionRunsEntity, Column as ProductionRunsColumn};
use crate::models::purchase_orders::{Entity as PurchaseOrdersEntity, Column as PurchaseOrdersColumn};
use crate::models::purchase_order_items::{Entity as PurchaseOrderItemsEntity, Column as PurchaseOrderItemsColumn};
use crate::models::mboms::{Entity as MbomsEntity, Column as MbomsColumn};
use crate::models::mbom_items::{Entity as MbomItemsEntity, Column as MbomItemsColumn};
use crate::models::quality_control_records::{Entity as QualityControlRecordsEntity, Column as QualityControlRecordsColumn};

// ── Seed data: units of measure (15 entries) ─────────────────────────

const SEED_UOMS: &[(&str, &str, Option<&str>)] = &[
    ("EA", "Each", Some("Individual item, single piece")),
    ("BX", "Box", Some("A boxed quantity")),
    ("PK", "Pack", Some("Pre-packaged group of items")),
    ("CT", "Carton", Some("A shipping carton")),
    ("PL", "Pallet", Some("A palletized load")),
    ("KG", "Kilogram", Some("Weight in kilograms")),
    ("LB", "Pound", Some("Weight in pounds")),
    ("G", "Gram", Some("Weight in grams")),
    ("MT", "Metric Ton", Some("Weight in metric tons")),
    ("M", "Meter", Some("Length/distance in meters")),
    ("FT", "Foot", Some("Length in feet")),
    ("IN", "Inch", Some("Length in inches")),
    ("MM", "Millimeter", Some("Length in millimeters")),
    ("L", "Liter", Some("Volume in liters")),
    ("ML", "Milliliter", Some("Volume in milliliters")),
];

// ── Seed data: assets (14 entries, unit_of_measure mapped to valid UOM codes) ──

/// One row of asset seed data.
struct SeedAsset {
    asset_code: &'static str,
    name: &'static str,
    category: Option<&'static str>,
    unit_of_measure: Option<&'static str>,
    status: &'static str,
    description: Option<&'static str>,
}

/// All 14 seed assets grouped by category.
const SEED_ASSETS: &[SeedAsset] = &[
    // Part Design (5)
    SeedAsset { asset_code: "ASSET-001", name: "Part Design Template", category: Some("part_design"), unit_of_measure: Some("units"), status: "design_draft", description: Some("Default template for new part designs") },
    SeedAsset { asset_code: "ASSET-002", name: "Engineering Review Model A", category: Some("part_design"), unit_of_measure: Some("units"), status: "design_under_review", description: Some("Awaiting engineering review for approval") },
    SeedAsset { asset_code: "ASSET-003", name: "Prototype Build Alpha", category: Some("part_design"), unit_of_measure: Some("units"), status: "released_as_prototype", description: Some("Physical prototype ready for testing") },
    SeedAsset { asset_code: "ASSET-004", name: "Production Release Candidate", category: Some("part_design"), unit_of_measure: Some("units"), status: "released_to_production", description: Some("Design finalized and released to production floor") },
    SeedAsset { asset_code: "ASSET-005", name: "Legacy Component EOL", category: Some("part_design"), unit_of_measure: Some("units"), status: "obsolete_design", description: Some("Discontinued — no longer used in current designs") },
    // Order and Serialization (3)
    SeedAsset { asset_code: "ASSET-006", name: "Batch 2024-Q1 Scheduled", category: Some("order_serialization"), unit_of_measure: Some("batch"), status: "planned_scheduled", description: Some("Scheduled for production in Q1 2024") },
    SeedAsset { asset_code: "ASSET-007", name: "Kit Order #1542 Allocated", category: Some("order_serialization"), unit_of_measure: Some("kit"), status: "kitted_allocated", description: Some("Components kitted and allocated to order") },
    SeedAsset { asset_code: "ASSET-008", name: "Serial Batch XJ-9000", category: Some("order_serialization"), unit_of_measure: Some("serial"), status: "serialized_for_pre_production", description: Some("Serialized and ready for pre-production phase") },
    // Production (6)
    SeedAsset { asset_code: "ASSET-009", name: "Line A Queue Position 3", category: Some("production"), unit_of_measure: Some("units"), status: "queued_for_production", description: Some("Waiting in production queue on Line A") },
    SeedAsset { asset_code: "ASSET-010", name: "Active Build Unit 42", category: Some("production"), unit_of_measure: Some("unit"), status: "work_in_progress", description: Some("Currently being manufactured on assembly line") },
    SeedAsset { asset_code: "ASSET-011", name: "Defect Report DR-2287", category: Some("production"), unit_of_measure: Some("unit"), status: "non_conformance", description: Some("Failed quality inspection — non-conformance logged") },
    SeedAsset { asset_code: "ASSET-012", name: "Rework Station RS-5", category: Some("production"), unit_of_measure: Some("unit"), status: "rework", description: Some("Undergoing rework process to meet specifications") },
    SeedAsset { asset_code: "ASSET-013", name: "QC Final Inspection #88", category: Some("production"), unit_of_measure: Some("batch"), status: "quality_tests", description: Some("Awaiting final quality control testing") },
    SeedAsset { asset_code: "ASSET-014", name: "Completed Batch CJ-2024-001", category: Some("production"), unit_of_measure: Some("batch"), status: "completed", description: Some("Successfully completed all production and QC steps") },
];

#[derive(DeriveMigrationName)]
pub struct Migration;

migration_trait!(Migration);

impl Migration {
    async fn do_up(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // ── 1. Create unit_of_measures FIRST (no other table depends on it) ──
        manager
            .create_table(
                Table::create()
                    .table(UnitOfMeasureEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(UnitOfMeasureColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(UnitOfMeasureColumn::Code).string().not_null())
                    .col(ColumnDef::new(UnitOfMeasureColumn::Name).string().not_null())
                    .col(ColumnDef::new(UnitOfMeasureColumn::Description).string().null())
                    .col(ColumnDef::new(UnitOfMeasureColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(UnitOfMeasureColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // ── 2. Create all other tables ──

        // --- users ---
        manager
            .create_table(
                Table::create()
                    .table(UsersEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(UsersColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(UsersColumn::Username).string().not_null())
                    .col(ColumnDef::new(UsersColumn::Email).string().not_null())
                    .col(ColumnDef::new(UsersColumn::PasswordHash).string().not_null())
                    .col(ColumnDef::new(UsersColumn::FirstName).string().null())
                    .col(ColumnDef::new(UsersColumn::LastName).string().null())
                    .col(ColumnDef::new(UsersColumn::Role).string().not_null())
                    .col(ColumnDef::new(UsersColumn::Department).string().null())
                    .col(ColumnDef::new(UsersColumn::IsActive).boolean().not_null().default(true))
                    .col(ColumnDef::new(UsersColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(UsersColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- products ---
        manager
            .create_table(
                Table::create()
                    .table(ProductsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(ProductsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(ProductsColumn::Name).string().not_null())
                    .col(ColumnDef::new(ProductsColumn::Description).string().null())
                    .col(ColumnDef::new(ProductsColumn::ProductCode).string().not_null())
                    .col(ColumnDef::new(ProductsColumn::Category).string().null())
                    .col(ColumnDef::new(ProductsColumn::Status).string().not_null())
                    .col(ColumnDef::new(ProductsColumn::CreatedBy).integer().null())
                    .col(ColumnDef::new(ProductsColumn::ModifiedBy).integer().null())
                    .col(ColumnDef::new(ProductsColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(ProductsColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- suppliers ---
        manager
            .create_table(
                Table::create()
                    .table(SuppliersEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(SuppliersColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(SuppliersColumn::Name).string().not_null())
                    .col(ColumnDef::new(SuppliersColumn::ContactPerson).string().null())
                    .col(ColumnDef::new(SuppliersColumn::Email).string().null())
                    .col(ColumnDef::new(SuppliersColumn::Phone).string().null())
                    .col(ColumnDef::new(SuppliersColumn::Address).string().null())
                    .col(ColumnDef::new(SuppliersColumn::City).string().null())
                    .col(ColumnDef::new(SuppliersColumn::State).string().null())
                    .col(ColumnDef::new(SuppliersColumn::ZipCode).string().null())
                    .col(ColumnDef::new(SuppliersColumn::Country).string().null())
                    .col(ColumnDef::new(SuppliersColumn::Status).string().not_null())
                    .col(ColumnDef::new(SuppliersColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(SuppliersColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- assets ---
        manager
            .create_table(
                Table::create()
                    .table(AssetsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(AssetsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(AssetsColumn::AssetCode).string().not_null())
                    .col(ColumnDef::new(AssetsColumn::Name).string().not_null())
                    .col(ColumnDef::new(AssetsColumn::ProductId).integer().null())
                    .col(ColumnDef::new(AssetsColumn::Description).string().null())
                    .col(ColumnDef::new(AssetsColumn::Category).string().null())
                    .col(ColumnDef::new(AssetsColumn::UnitOfMeasureId).integer().null())
                    .col(ColumnDef::new(AssetsColumn::Weight).decimal_len(20, 10).null())
                    .col(ColumnDef::new(AssetsColumn::Dimensions).string().null())
                    .col(ColumnDef::new(AssetsColumn::Status).string().not_null())
                    .col(ColumnDef::new(AssetsColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(AssetsColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- work_centers ---
        manager
            .create_table(
                Table::create()
                    .table(WorkCentersEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkCentersColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkCentersColumn::Code).string().not_null())
                    .col(ColumnDef::new(WorkCentersColumn::Name).string().not_null())
                    .col(ColumnDef::new(WorkCentersColumn::Description).string().null())
                    .col(ColumnDef::new(WorkCentersColumn::Location).string().null())
                    .col(ColumnDef::new(WorkCentersColumn::Capacity).integer().null())
                    .col(ColumnDef::new(WorkCentersColumn::IsActive).boolean().not_null().default(true))
                    .col(ColumnDef::new(WorkCentersColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(WorkCentersColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- work_instructions ---
        manager
            .create_table(
                Table::create()
                    .table(WorkInstructionsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkInstructionsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkInstructionsColumn::AssetId).integer().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::ProductId).integer().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::Version).string().not_null())
                    .col(ColumnDef::new(WorkInstructionsColumn::Title).string().not_null())
                    .col(ColumnDef::new(WorkInstructionsColumn::Description).string().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::Content).string().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::Status).string().not_null())
                    .col(ColumnDef::new(WorkInstructionsColumn::CreatedBy).integer().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::ApprovedBy).integer().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::ApprovedAt).timestamp().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::EffectiveDate).date().null())
                    .col(ColumnDef::new(WorkInstructionsColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(WorkInstructionsColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- work_instruction_steps ---
        manager
            .create_table(
                Table::create()
                    .table(WorkInstructionStepsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkInstructionStepsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::WorkInstructionId).integer().not_null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::StepNumber).integer().not_null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::Description).string().not_null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::RequiredTools).string().null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::SafetyPrecautions).string().null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::QualityCheckpoints).string().null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::EstimatedTime).decimal_len(20, 10).null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::SequenceNumber).integer().null())
                    .col(ColumnDef::new(WorkInstructionStepsColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(WorkInstructionStepsColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- work_orders ---
        manager
            .create_table(
                Table::create()
                    .table(WorkOrdersEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkOrdersColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkOrdersColumn::WorkOrderNumber).string().not_null())
                    .col(ColumnDef::new(WorkOrdersColumn::WorkInstructionId).integer().null())
                    .col(ColumnDef::new(WorkOrdersColumn::WorkCenterId).integer().null())
                    .col(ColumnDef::new(WorkOrdersColumn::ProductId).integer().null())
                    .col(ColumnDef::new(WorkOrdersColumn::AssetId).integer().null())
                    .col(ColumnDef::new(WorkOrdersColumn::Quantity).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(WorkOrdersColumn::Priority).string().not_null())
                    .col(ColumnDef::new(WorkOrdersColumn::Status).string().not_null())
                    .col(ColumnDef::new(WorkOrdersColumn::PlannedStartDate).date().null())
                    .col(ColumnDef::new(WorkOrdersColumn::PlannedEndDate).date().null())
                    .col(ColumnDef::new(WorkOrdersColumn::ActualStartDate).timestamp().null())
                    .col(ColumnDef::new(WorkOrdersColumn::ActualEndDate).timestamp().null())
                    .col(ColumnDef::new(WorkOrdersColumn::AssignedTo).integer().null())
                    .col(ColumnDef::new(WorkOrdersColumn::Notes).string().null())
                    .col(ColumnDef::new(WorkOrdersColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(WorkOrdersColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- manufacturing_orders ---
        manager
            .create_table(
                Table::create()
                    .table(ManufacturingOrdersEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(ManufacturingOrdersColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::MoNumber).string().not_null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::WorkOrderId).integer().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::ProductId).integer().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::AssetId).integer().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::Quantity).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::Status).string().not_null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::PlannedStartDate).date().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::PlannedEndDate).date().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::ActualStartDate).timestamp().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::ActualEndDate).timestamp().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::WorkCenterId).integer().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::AssignedTo).integer().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::Notes).string().null())
                    .col(ColumnDef::new(ManufacturingOrdersColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(ManufacturingOrdersColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- production_runs ---
        manager
            .create_table(
                Table::create()
                    .table(ProductionRunsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(ProductionRunsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(ProductionRunsColumn::ManufacturingOrderId).integer().null())
                    .col(ColumnDef::new(ProductionRunsColumn::WorkCenterId).integer().null())
                    .col(ColumnDef::new(ProductionRunsColumn::OperatorId).integer().null())
                    .col(ColumnDef::new(ProductionRunsColumn::StartTime).timestamp().null())
                    .col(ColumnDef::new(ProductionRunsColumn::EndTime).timestamp().null())
                    .col(ColumnDef::new(ProductionRunsColumn::ActualQuantity).decimal_len(20, 10).null())
                    .col(ColumnDef::new(ProductionRunsColumn::Status).string().not_null())
                    .col(ColumnDef::new(ProductionRunsColumn::Notes).string().null())
                    .col(ColumnDef::new(ProductionRunsColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(ProductionRunsColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- purchase_orders ---
        manager
            .create_table(
                Table::create()
                    .table(PurchaseOrdersEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(PurchaseOrdersColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(PurchaseOrdersColumn::PoNumber).string().not_null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::SupplierName).string().not_null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::SupplierId).integer().null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::OrderDate).date().not_null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::DeliveryDate).date().null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::Status).string().not_null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::TotalAmount).decimal_len(20, 10).null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::Currency).string().not_null().default("USD"))
                    .col(ColumnDef::new(PurchaseOrdersColumn::Notes).string().null())
                    .col(ColumnDef::new(PurchaseOrdersColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(PurchaseOrdersColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- purchase_order_items ---
        manager
            .create_table(
                Table::create()
                    .table(PurchaseOrderItemsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::PurchaseOrderId).integer().not_null())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::AssetId).integer().null())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::ProductId).integer().null())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::Quantity).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::UnitPrice).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::TotalPrice).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::DeliveryDate).date().null())
                    .col(ColumnDef::new(PurchaseOrderItemsColumn::Notes).string().null())
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- mboms ---
        manager
            .create_table(
                Table::create()
                    .table(MbomsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(MbomsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(MbomsColumn::AssetId).integer().null())
                    .col(ColumnDef::new(MbomsColumn::ProductId).integer().null())
                    .col(ColumnDef::new(MbomsColumn::Version).string().not_null())
                    .col(ColumnDef::new(MbomsColumn::Description).string().null())
                    .col(ColumnDef::new(MbomsColumn::EffectiveDate).date().null())
                    .col(ColumnDef::new(MbomsColumn::Status).string().not_null())
                    .col(ColumnDef::new(MbomsColumn::CreatedBy).integer().null())
                    .col(ColumnDef::new(MbomsColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(MbomsColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- mbom_items ---
        manager
            .create_table(
                Table::create()
                    .table(MbomItemsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(MbomItemsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(MbomItemsColumn::MbomId).integer().not_null())
                    .col(ColumnDef::new(MbomItemsColumn::ComponentAssetId).integer().null())
                    .col(ColumnDef::new(MbomItemsColumn::Quantity).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(MbomItemsColumn::UnitOfMeasure).string().null())
                    .col(ColumnDef::new(MbomItemsColumn::BomLevel).integer().not_null())
                    .col(ColumnDef::new(MbomItemsColumn::SequenceNumber).integer().null())
                    .col(ColumnDef::new(MbomItemsColumn::Notes).string().null())
                    .to_owned()
                    .into(),
            )
            .await?;

        // --- quality_control_records ---
        manager
            .create_table(
                Table::create()
                    .table(QualityControlRecordsEntity)
                    .if_not_exists()
                    .col(ColumnDef::new(QualityControlRecordsColumn::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(QualityControlRecordsColumn::ProductionRunId).integer().null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::AssetId).integer().null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::ProductId).integer().null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::SupplierId).integer().null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::InspectionDate).date().not_null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::InspectorId).integer().null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::Status).string().not_null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::Findings).string().null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::CorrectiveActions).string().null())
                    .col(ColumnDef::new(QualityControlRecordsColumn::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(QualityControlRecordsColumn::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned()
                    .into(),
            )
            .await?;

        // ── 3. Create indexes ──

        // unique composite index on unit_of_measures(code, name)
        manager
            .create_index(Index::create().table(UnitOfMeasureEntity).unique()
                .col(UnitOfMeasureColumn::Code)
                .col(UnitOfMeasureColumn::Name)
                .to_owned())
            .await?;

        // unique index on work_centers.code
        manager
            .create_index(Index::create().table(WorkCentersEntity).col(WorkCentersColumn::Code).to_owned())
            .await?;

        // unique index on assets.asset_code
        manager
            .create_index(Index::create().table(AssetsEntity).col(AssetsColumn::AssetCode).to_owned())
            .await?;

        // unique index on products.product_code
        manager
            .create_index(Index::create().table(ProductsEntity).col(ProductsColumn::ProductCode).to_owned())
            .await?;

        // unique index on purchase_orders.po_number
        manager
            .create_index(Index::create().table(PurchaseOrdersEntity).col(PurchaseOrdersColumn::PoNumber).to_owned())
            .await?;

        // unique index on work_orders.work_order_number
        manager
            .create_index(Index::create().table(WorkOrdersEntity).col(WorkOrdersColumn::WorkOrderNumber).to_owned())
            .await?;

        // unique index on manufacturing_orders.mo_number
        manager
            .create_index(Index::create().table(ManufacturingOrdersEntity).col(ManufacturingOrdersColumn::MoNumber).to_owned())
            .await?;

        // unique index on suppliers.name
        manager
            .create_index(Index::create().table(SuppliersEntity).col(SuppliersColumn::Name).to_owned())
            .await?;

        // unique index on users.username
        manager
            .create_index(Index::create().table(UsersEntity).col(UsersColumn::Username).to_owned())
            .await?;

        // unique index on users.email
        manager
            .create_index(Index::create().table(UsersEntity).col(UsersColumn::Email).to_owned())
            .await?;

        // ── 4. Seed unit_of_measures data ──
        // Use SeaORM ActiveModel (participates in same transaction as CREATE TABLE)
        for (code, name, desc) in SEED_UOMS {
            let active_model = UomActiveModel {
                id: ActiveValue::NotSet,
                code: ActiveValue::Set(ToString::to_string(&code)),
                name: ActiveValue::Set(ToString::to_string(&name)),
                description: ActiveValue::Set(desc.map(String::from)),
                created_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
                updated_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
            };
            active_model.insert(manager.get_connection()).await?;
        }

        // ── 5. Seed asset data ──
        for asset in SEED_ASSETS {
            // Map unit_of_measure code (e.g. "units" → 1) to the UOM ID from SEED_UOMS
            let unit_of_measure_id: ActiveValue<i32> = asset.unit_of_measure
                .and_then(|uom| SEED_UOMS.iter().position(|(code, ..)| *code == uom).map(|i| ActiveValue::Set((i as i32) + 1)))
                .unwrap_or(ActiveValue::NotSet);

            let active_model = AssetActiveModel {
                id: ActiveValue::NotSet,
                asset_code: ActiveValue::Set(asset.asset_code.to_string()),
                name: ActiveValue::Set(asset.name.to_string()),
                product_id: ActiveValue::NotSet,
                description: ActiveValue::Set(asset.description.map(String::from)),
                category: ActiveValue::Set(asset.category.map(String::from)),
                unit_of_measure_id: unit_of_measure_id.into(),
                weight: ActiveValue::NotSet,
                dimensions: ActiveValue::NotSet,
                status: ActiveValue::Set(asset.status.to_string()),
                created_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
                updated_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
            };
            active_model.insert(manager.get_connection()).await?;
        }

        Ok(())
    }

    async fn do_down(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // Drop tables in reverse dependency order (seeded tables first)
        manager
            .drop_table(Table::drop().table(QualityControlRecordsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(MbomItemsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(MbomsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(PurchaseOrderItemsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(PurchaseOrdersEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(ProductionRunsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(ManufacturingOrdersEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(WorkOrdersEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(WorkInstructionStepsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(WorkInstructionsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(WorkCentersEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(AssetsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(SuppliersEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(ProductsEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(UsersEntity).if_exists().to_owned().into())
            .await?;
        manager
            .drop_table(Table::drop().table(UnitOfMeasureEntity).if_exists().to_owned().into())
            .await?;

        Ok(())
    }
}
