/// Consolidated schema migration creating all MES tables using PostgreSQL ENUM types.
///
/// This single migration replaces the original three migrations (initial_schema,
/// seed_assets, unit_of_measures). It creates all tables in dependency order:
///   1. 12 PostgreSQL ENUM types (raw SQL — no SeaORM API exists)
///   2. All 13 MES tables (5 non-ENUM via builder API, 8 ENUM via raw SQL)
///   3. Create indexes (raw SQL — no SeaORM builder for indexes)
///   4. Seed data (unit_of_measures, then assets)

use sea_orm_migration::prelude::*;
use sea_orm::ActiveValue;
use sea_orm::ActiveModelTrait;
use std::string::ToString;

use crate::migration::exec_raw_sql;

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

// ── Seed data: assets (14 entries, all asset_status_type values) ──────

struct SeedAsset {
    asset_code: &'static str,
    name: &'static str,
    category: Option<&'static str>,
    unit_of_measure: Option<&'static str>,
    status: &'static str,
    description: Option<&'static str>,
}

const SEED_ASSETS: &[SeedAsset] = &[
    // Part Design (5)
    SeedAsset { asset_code: "ASSET-001", name: "Part Design Template", category: Some("part_design"), unit_of_measure: Some("EA"), status: "design_draft", description: Some("Default template for new part designs") },
    SeedAsset { asset_code: "ASSET-002", name: "Engineering Review Model A", category: Some("part_design"), unit_of_measure: Some("EA"), status: "design_under_review", description: Some("Awaiting engineering review for approval") },
    SeedAsset { asset_code: "ASSET-003", name: "Prototype Build Alpha", category: Some("part_design"), unit_of_measure: Some("EA"), status: "released_as_prototype", description: Some("Physical prototype ready for testing") },
    SeedAsset { asset_code: "ASSET-004", name: "Production Release Candidate", category: Some("part_design"), unit_of_measure: Some("EA"), status: "released_to_production", description: Some("Design finalized and released to production floor") },
    SeedAsset { asset_code: "ASSET-005", name: "Legacy Component EOL", category: Some("part_design"), unit_of_measure: Some("EA"), status: "obsolete_design", description: Some("Discontinued — no longer used in current designs") },
    // Order and Serialization (3)
    SeedAsset { asset_code: "ASSET-006", name: "Batch 2024-Q1 Scheduled", category: Some("order_serialization"), unit_of_measure: Some("EA"), status: "planned_scheduled", description: Some("Scheduled for production in Q1 2024") },
    SeedAsset { asset_code: "ASSET-007", name: "Kit Order #1542 Allocated", category: Some("order_serialization"), unit_of_measure: Some("EA"), status: "kitted_allocated", description: Some("Components kitted and allocated to order") },
    SeedAsset { asset_code: "ASSET-008", name: "Serial Batch XJ-9000", category: Some("order_serialization"), unit_of_measure: Some("EA"), status: "serialized_for_pre_production", description: Some("Serialized and ready for pre-production phase") },
    // Production (6)
    SeedAsset { asset_code: "ASSET-009", name: "Line A Queue Position 3", category: Some("production"), unit_of_measure: Some("EA"), status: "queued_for_production", description: Some("Waiting in production queue on Line A") },
    SeedAsset { asset_code: "ASSET-010", name: "Active Build Unit 42", category: Some("production"), unit_of_measure: Some("EA"), status: "work_in_progress", description: Some("Currently being manufactured on assembly line") },
    SeedAsset { asset_code: "ASSET-011", name: "Defect Report DR-2287", category: Some("production"), unit_of_measure: Some("EA"), status: "non_conformance", description: Some("Failed quality inspection — non-conformance logged") },
    SeedAsset { asset_code: "ASSET-012", name: "Rework Station RS-5", category: Some("production"), unit_of_measure: Some("EA"), status: "rework", description: Some("Undergoing rework process to meet specifications") },
    SeedAsset { asset_code: "ASSET-013", name: "QC Final Inspection #88", category: Some("production"), unit_of_measure: Some("EA"), status: "quality_tests", description: Some("Awaiting final quality control testing") },
    SeedAsset { asset_code: "ASSET-014", name: "Completed Batch CJ-2024-001", category: Some("production"), unit_of_measure: Some("EA"), status: "completed", description: Some("Successfully completed all production and QC steps") },
];

/// ── ENUM type names shared between do_up and do_down ────────────────
const ENUM_TYPES: &[&str] = &[
    "asset_status_type",
    "product_status_type",
    "supplier_status_type",
    "work_order_status_type",
    "manufacturing_order_status_type",
    "production_run_status_type",
    "quality_control_status_type",
    "purchase_order_status_type",
    "work_instruction_status_type",
    "mbom_status_type",
    "procurement_type_enum",
    "bom_level_type",
];

// ── Iden enums for non-ENUM (builder API) tables ────────────────────

#[derive(Iden)]
enum UnitOfMeasure {
    #[iden = "unit_of_measures"]
    Table,
    Id,
    Code,
    Name,
    Description,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum User {
    #[iden = "users"]
    Table,
    Id,
    Username,
    Email,
    PasswordHash,
    FirstName,
    LastName,
    Role,
    Department,
    IsActive,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum WorkCenter {
    #[iden = "work_centers"]
    Table,
    Id,
    Code,
    Name,
    Description,
    Location,
    Capacity,
    IsActive,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum WorkInstructionStep {
    #[iden = "work_instruction_steps"]
    Table,
    Id,
    WorkInstructionId,
    StepNumber,
    Description,
    RequiredTools,
    SafetyPrecautions,
    QualityCheckpoints,
    EstimatedTime,
    SequenceNumber,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum PurchaseOrderItem {
    #[iden = "purchase_order_items"]
    Table,
    Id,
    PurchaseOrderId,
    AssetId,
    ProductId,
    Quantity,
    UnitPrice,
    TotalPrice,
    DeliveryDate,
    Notes,
}

/// ── Iden enums for ENUM tables (used in raw SQL only) ──────────────

#[derive(Iden)]
#[allow(dead_code)]
enum Product {
    #[iden = "products"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum Supplier {
    #[iden = "suppliers"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum Asset {
    #[iden = "assets"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum WorkInstruction {
    #[iden = "work_instructions"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum WorkOrder {
    #[iden = "work_orders"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum ManufacturingOrder {
    #[iden = "manufacturing_orders"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum ProductionRun {
    #[iden = "production_runs"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum PurchaseOrder {
    #[iden = "purchase_orders"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum Mbom {
    #[iden = "mboms"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum MbomItem {
    #[iden = "mbom_items"]
    Table,
}

#[derive(Iden)]
#[allow(dead_code)]
enum QualityControlRecord {
    #[iden = "quality_control_records"]
    Table,
}

// ── Import entity for seeding only (ActiveModel for INSERT) ──────────

use crate::models::unit_of_measures::ActiveModel as UomActiveModel;

/// Migration struct — required by the migration_trait! macro.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        self.do_up(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        self.do_down(manager).await
    }
}

impl Migration {
    async fn do_up(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // ═══════════════════════════════════════════════════════════════
        // 1. Drop + create all 12 PostgreSQL ENUM types (raw SQL)
        // ═══════════════════════════════════════════════════════════════

        for &t in ENUM_TYPES {
            let _ = exec_raw_sql(manager, format!("DROP TYPE IF EXISTS {t}").as_str()).await;
        }

        exec_raw_sql(
            manager,
            r#"CREATE TYPE asset_status_type AS ENUM ('design_draft', 'design_under_review', 'released_as_prototype', 'released_to_production', 'obsolete_design', 'planned_scheduled', 'kitted_allocated', 'serialized_for_pre_production', 'queued_for_production', 'work_in_progress', 'non_conformance', 'rework', 'quality_tests', 'completed')"#,
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE product_status_type AS ENUM ('active', 'inactive', 'discontinued')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE supplier_status_type AS ENUM ('active', 'inactive', 'qualified', 'blacklisted')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE work_order_status_type AS ENUM ('pending', 'approved', 'in_progress', 'completed', 'cancelled')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE manufacturing_order_status_type AS ENUM ('pending', 'approved', 'in_progress', 'completed', 'cancelled')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE production_run_status_type AS ENUM ('planned', 'in_progress', 'completed', 'cancelled')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE quality_control_status_type AS ENUM ('pending', 'passed', 'failed')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE purchase_order_status_type AS ENUM ('open', 'confirmed', 'received', 'partial', 'cancelled')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE work_instruction_status_type AS ENUM ('draft', 'approved', 'active', 'obsolete')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE mbom_status_type AS ENUM ('draft', 'approved', 'active')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE procurement_type_enum AS ENUM ('buy', 'make', 'outsource')",
        )
        .await?;

        exec_raw_sql(
            manager,
            "CREATE TYPE bom_level_type AS ENUM ('final_product', 'sub_assembly', 'part')",
        )
        .await?;

        // ═══════════════════════════════════════════════════════════════
        // 2. Create 5 non-ENUM tables (SeaORM builder API)
        // ═══════════════════════════════════════════════════════════════

        // unit_of_measures
        manager
            .create_table(
                Table::create()
                    .table(UnitOfMeasure::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(UnitOfMeasure::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(UnitOfMeasure::Code).string_len(10).not_null())
                    .col(ColumnDef::new(UnitOfMeasure::Name).string_len(100).not_null())
                    .col(ColumnDef::new(UnitOfMeasure::Description).string().null())
                    .col(ColumnDef::new(UnitOfMeasure::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(UnitOfMeasure::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // users
        manager
            .create_table(
                Table::create()
                    .table(User::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(User::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(User::Username).string_len(50).not_null())
                    .col(ColumnDef::new(User::Email).string_len(255).not_null())
                    .col(ColumnDef::new(User::PasswordHash).string_len(255).not_null())
                    .col(ColumnDef::new(User::FirstName).string_len(100).null())
                    .col(ColumnDef::new(User::LastName).string_len(100).null())
                    .col(ColumnDef::new(User::Role).string_len(50).not_null())
                    .col(ColumnDef::new(User::Department).string_len(100).null())
                    .col(ColumnDef::new(User::IsActive).boolean().not_null().default(true))
                    .col(ColumnDef::new(User::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(User::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // work_centers
        manager
            .create_table(
                Table::create()
                    .table(WorkCenter::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkCenter::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkCenter::Code).string_len(50).not_null())
                    .col(ColumnDef::new(WorkCenter::Name).string_len(255).not_null())
                    .col(ColumnDef::new(WorkCenter::Description).text().null())
                    .col(ColumnDef::new(WorkCenter::Location).string_len(255).null())
                    .col(ColumnDef::new(WorkCenter::Capacity).integer().null())
                    .col(ColumnDef::new(WorkCenter::IsActive).boolean().not_null().default(true))
                    .col(ColumnDef::new(WorkCenter::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(WorkCenter::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // work_instruction_steps
        manager
            .create_table(
                Table::create()
                    .table(WorkInstructionStep::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkInstructionStep::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkInstructionStep::WorkInstructionId).integer().not_null())
                    .col(ColumnDef::new(WorkInstructionStep::StepNumber).integer().not_null())
                    .col(ColumnDef::new(WorkInstructionStep::Description).text().not_null())
                    .col(ColumnDef::new(WorkInstructionStep::RequiredTools).text().null())
                    .col(ColumnDef::new(WorkInstructionStep::SafetyPrecautions).text().null())
                    .col(ColumnDef::new(WorkInstructionStep::QualityCheckpoints).text().null())
                    .col(ColumnDef::new(WorkInstructionStep::EstimatedTime).decimal_len(20, 10).null())
                    .col(ColumnDef::new(WorkInstructionStep::SequenceNumber).integer().null())
                    .col(ColumnDef::new(WorkInstructionStep::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(WorkInstructionStep::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // purchase_order_items
        manager
            .create_table(
                Table::create()
                    .table(PurchaseOrderItem::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(PurchaseOrderItem::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(PurchaseOrderItem::PurchaseOrderId).integer().not_null())
                    .col(ColumnDef::new(PurchaseOrderItem::AssetId).integer().null())
                    .col(ColumnDef::new(PurchaseOrderItem::ProductId).integer().null())
                    .col(ColumnDef::new(PurchaseOrderItem::Quantity).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(PurchaseOrderItem::UnitPrice).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(PurchaseOrderItem::TotalPrice).decimal_len(20, 10).not_null())
                    .col(ColumnDef::new(PurchaseOrderItem::DeliveryDate).date().null())
                    .col(ColumnDef::new(PurchaseOrderItem::Notes).text().null())
                    .to_owned(),
            )
            .await?;

        // ═══════════════════════════════════════════════════════════════
        // 3. Create 8 ENUM tables (raw SQL — SeaORM 2.x has no ENUM API)
        //    (products, suppliers, assets, work_orders, manufacturing_orders,
        //     production_runs, work_instructions, purchase_orders, mboms,
        //     mbom_items, quality_control_records)
        // ═══════════════════════════════════════════════════════════════

        // products
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS products (
                id SERIAL PRIMARY KEY,
                name VARCHAR(255) NOT NULL,
                description TEXT,
                product_code VARCHAR(50) NOT NULL,
                category VARCHAR(100),
                status product_status_type NOT NULL DEFAULT 'active',
                created_by INTEGER,
                modified_by INTEGER,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // suppliers
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS suppliers (
                id SERIAL PRIMARY KEY,
                name VARCHAR(255) NOT NULL,
                contact_person VARCHAR(255),
                email VARCHAR(255),
                phone VARCHAR(50),
                address VARCHAR(255),
                city VARCHAR(100),
                state VARCHAR(100),
                zip_code VARCHAR(20),
                country VARCHAR(100),
                status supplier_status_type NOT NULL DEFAULT 'active',
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // assets
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS assets (
                id SERIAL PRIMARY KEY,
                asset_code VARCHAR(50) NOT NULL,
                name VARCHAR(255) NOT NULL,
                product_id INTEGER,
                description TEXT,
                category VARCHAR(100),
                unit_of_measure_id INTEGER,
                weight DECIMAL(20,10),
                dimensions VARCHAR(100),
                status asset_status_type NOT NULL DEFAULT 'design_draft',
                procurement_type procurement_type_enum NOT NULL DEFAULT 'make'::procurement_type_enum,
                vendor_id INTEGER,
                version_id INTEGER,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // work_instructions
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS work_instructions (
                id SERIAL PRIMARY KEY,
                asset_id INTEGER,
                product_id INTEGER,
                version VARCHAR(20) NOT NULL,
                title VARCHAR(255) NOT NULL,
                description TEXT,
                content TEXT,
                status work_instruction_status_type NOT NULL DEFAULT 'draft'::work_instruction_status_type,
                created_by INTEGER,
                approved_by INTEGER,
                approved_at TIMESTAMP,
                effective_date DATE,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // work_orders
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS work_orders (
                id SERIAL PRIMARY KEY,
                work_order_number VARCHAR(50) NOT NULL,
                work_instruction_id INTEGER,
                work_center_id INTEGER,
                product_id INTEGER,
                asset_id INTEGER,
                quantity DECIMAL(20,10) NOT NULL,
                priority VARCHAR(20) NOT NULL,
                status work_order_status_type NOT NULL DEFAULT 'pending'::work_order_status_type,
                planned_start_date DATE,
                planned_end_date DATE,
                actual_start_date TIMESTAMP,
                actual_end_date TIMESTAMP,
                assigned_to INTEGER,
                notes TEXT,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // manufacturing_orders
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS manufacturing_orders (
                id SERIAL PRIMARY KEY,
                mo_number VARCHAR(50) NOT NULL,
                work_order_id INTEGER,
                product_id INTEGER,
                asset_id INTEGER,
                quantity DECIMAL(20,10) NOT NULL,
                status manufacturing_order_status_type NOT NULL DEFAULT 'pending'::manufacturing_order_status_type,
                planned_start_date DATE,
                planned_end_date DATE,
                actual_start_date TIMESTAMP,
                actual_end_date TIMESTAMP,
                work_center_id INTEGER,
                assigned_to INTEGER,
                notes TEXT,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // production_runs
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS production_runs (
                id SERIAL PRIMARY KEY,
                manufacturing_order_id INTEGER,
                work_center_id INTEGER,
                operator_id INTEGER,
                start_time TIMESTAMP,
                end_time TIMESTAMP,
                actual_quantity DECIMAL(20,10),
                status production_run_status_type NOT NULL DEFAULT 'planned'::production_run_status_type,
                notes TEXT,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // purchase_orders
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS purchase_orders (
                id SERIAL PRIMARY KEY,
                po_number VARCHAR(50) NOT NULL,
                supplier_name VARCHAR(255) NOT NULL,
                supplier_id INTEGER,
                order_date DATE NOT NULL,
                delivery_date DATE,
                status purchase_order_status_type NOT NULL DEFAULT 'open'::purchase_order_status_type,
                total_amount DECIMAL(20,10),
                currency VARCHAR(10) NOT NULL DEFAULT 'USD',
                notes TEXT,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // mboms
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS mboms (
                id SERIAL PRIMARY KEY,
                asset_id INTEGER,
                product_id INTEGER,
                version VARCHAR(20) NOT NULL,
                description TEXT,
                effective_date DATE,
                status mbom_status_type NOT NULL DEFAULT 'draft'::mbom_status_type,
                created_by INTEGER,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // mbom_items
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS mbom_items (
                id SERIAL PRIMARY KEY,
                mbom_id INTEGER NOT NULL,
                component_asset_id INTEGER,
                quantity DECIMAL(20,10) NOT NULL,
                bom_level bom_level_type NOT NULL DEFAULT 'part'::bom_level_type,
                sequence_number INTEGER,
                notes TEXT
            )"#,
        )
        .await?;

        // quality_control_records
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS quality_control_records (
                id SERIAL PRIMARY KEY,
                production_run_id INTEGER,
                asset_id INTEGER,
                product_id INTEGER,
                supplier_id INTEGER,
                inspection_date DATE NOT NULL,
                inspector_id INTEGER,
                status quality_control_status_type NOT NULL DEFAULT 'pending'::quality_control_status_type,
                findings TEXT,
                corrective_actions TEXT,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            )"#,
        )
        .await?;

        // ═══════════════════════════════════════════════════════════════
        // 4. Create indexes (raw SQL — no SeaORM builder for indexes)
        // ═══════════════════════════════════════════════════════════════

        exec_raw_sql(manager, "CREATE UNIQUE INDEX IF NOT EXISTS uq_unit_of_measures_code_name ON unit_of_measures(code, name)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_work_centers_code ON work_centers(code)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_assets_asset_code ON assets(asset_code)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_products_product_code ON products(product_code)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_purchase_orders_po_number ON purchase_orders(po_number)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_work_orders_work_order_number ON work_orders(work_order_number)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_manufacturing_orders_mo_number ON manufacturing_orders(mo_number)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_suppliers_name ON suppliers(name)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_users_username ON users(username)").await?;
        exec_raw_sql(manager, "CREATE INDEX IF NOT EXISTS idx_users_email ON users(email)").await?;

        // ═══════════════════════════════════════════════════════════════
        // 5. Seed unit_of_measures (text columns — ActiveModel OK)
        // ═══════════════════════════════════════════════════════════════

        for (code, name, desc) in SEED_UOMS {
            let active_model = UomActiveModel {
                id: ActiveValue::NotSet,
                code: ActiveValue::Set(ToString::to_string(code)),
                name: ActiveValue::Set(ToString::to_string(name)),
                description: ActiveValue::Set(desc.map(String::from)),
                created_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
                updated_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
            };
            active_model.insert(manager.get_connection()).await?;
        }

        // ═══════════════════════════════════════════════════════════════
        // 6. Seed asset data — raw SQL with explicit enum casts.
        //    14 columns matching 14 values (id is auto-increment).
        // ═══════════════════════════════════════════════════════════════

        for asset in SEED_ASSETS {
            let uom_id: i32 = asset
                .unit_of_measure
                .and_then(|uom| SEED_UOMS.iter().position(|(c, ..)| *c == uom).map(|i| (i as i32) + 1))
                .unwrap_or(0);

            let description = asset
                .description
                .as_ref()
                .map(|s| format!("'{}'", s.replace("'", "''")))
                .unwrap_or_else(|| "NULL".to_string());
            let category = asset
                .category
                .as_ref()
                .map(|s| format!("'{}'", s.replace("'", "''")))
                .unwrap_or_else(|| "NULL".to_string());
            // Plain status string — PostgreSQL implicitly casts to ENUM
            let status = asset.status;
            let procurement = "'make'::procurement_type_enum";

            exec_raw_sql(
                manager,
                &format!(
                    "INSERT INTO assets (asset_code, name, product_id, description, category, unit_of_measure_id, weight, dimensions, status, procurement_type, vendor_id, version_id, created_at, updated_at) VALUES ('{}', '{}', 0, {}, {}, {}, NULL, NULL, '{}', {}, NULL, NULL, NOW(), NOW());",
                    asset.asset_code,
                    asset.name,
                    description,
                    category,
                    uom_id,
                    status,
                    procurement,
                ),
            ).await?;
        }

        Ok(())
    }

    async fn do_down(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // Drop all tables in reverse dependency order (raw SQL — SeaORM 2.x)
        exec_raw_sql(manager, "DROP TABLE IF EXISTS quality_control_records CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS mbom_items CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS mboms CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS purchase_order_items CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS purchase_orders CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS production_runs CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS manufacturing_orders CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS work_orders CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS work_instruction_steps CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS work_instructions CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS work_centers CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS assets CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS suppliers CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS products CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS users CASCADE").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS unit_of_measures CASCADE").await?;

        // Drop all ENUM types (must come after tables)
        for &enum_type in ENUM_TYPES {
            exec_raw_sql(manager, format!("DROP TYPE IF EXISTS {}", enum_type).as_str()).await?;
        }

        Ok(())
    }
}
