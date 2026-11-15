use sea_orm_migration::prelude::*;

/// Initial schema migration creating all MES tables.
///
/// This migration creates the full set of tables matching the SeaORM models:
/// users, products, suppliers, assets, work_centers, work_instructions,
/// work_instruction_steps, work_orders, manufacturing_orders, production_runs,
/// purchase_orders, purchase_order_items, mboms, mbom_items, and
/// quality_control_records.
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
    async fn do_up(&self, mgr: &SchemaManager<'_>) -> Result<(), DbErr> {

        // --- users ---
        mgr.create_table(
            Table::create()
                .table(User::Table)
                .if_not_exists()
                .col(ColumnDef::new(User::Id).integer().not_null())
                .col(ColumnDef::new(User::Username).string().not_null())
                .col(ColumnDef::new(User::Email).string().not_null())
                .col(ColumnDef::new(User::PasswordHash).string().not_null())
                .col(ColumnDef::new(User::FirstName).string().null())
                .col(ColumnDef::new(User::LastName).string().null())
                .col(ColumnDef::new(User::Role).string().not_null())
                .col(ColumnDef::new(User::Department).string().null())
                .col(ColumnDef::new(User::IsActive).boolean().not_null().default(true))
                .col(ColumnDef::new(User::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(User::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(User::Id).name("pk_users"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- products ---
        mgr.create_table(
            Table::create()
                .table(Product::Table)
                .if_not_exists()
                .col(ColumnDef::new(Product::Id).integer().not_null())
                .col(ColumnDef::new(Product::Name).string().not_null())
                .col(ColumnDef::new(Product::Description).string().null())
                .col(ColumnDef::new(Product::ProductCode).string().not_null())
                .col(ColumnDef::new(Product::Category).string().null())
                .col(ColumnDef::new(Product::Status).string().not_null())
                .col(ColumnDef::new(Product::CreatedBy).integer().null())
                .col(ColumnDef::new(Product::ModifiedBy).integer().null())
                .col(ColumnDef::new(Product::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(Product::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(Product::Id).name("pk_products"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- suppliers ---
        mgr.create_table(
            Table::create()
                .table(Supplier::Table)
                .if_not_exists()
                .col(ColumnDef::new(Supplier::Id).integer().not_null())
                .col(ColumnDef::new(Supplier::Name).string().not_null())
                .col(ColumnDef::new(Supplier::ContactPerson).string().null())
                .col(ColumnDef::new(Supplier::Email).string().null())
                .col(ColumnDef::new(Supplier::Phone).string().null())
                .col(ColumnDef::new(Supplier::Address).string().null())
                .col(ColumnDef::new(Supplier::City).string().null())
                .col(ColumnDef::new(Supplier::State).string().null())
                .col(ColumnDef::new(Supplier::ZipCode).string().null())
                .col(ColumnDef::new(Supplier::Country).string().null())
                .col(ColumnDef::new(Supplier::Status).string().not_null())
                .col(ColumnDef::new(Supplier::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(Supplier::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(Supplier::Id).name("pk_suppliers"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- assets ---
        mgr.create_table(
            Table::create()
                .table(Asset::Table)
                .if_not_exists()
                .col(ColumnDef::new(Asset::Id).integer().not_null())
                .col(ColumnDef::new(Asset::AssetCode).string().not_null())
                .col(ColumnDef::new(Asset::Name).string().not_null())
                .col(ColumnDef::new(Asset::ProductId).integer().null())
                .col(ColumnDef::new(Asset::Description).string().null())
                .col(ColumnDef::new(Asset::Category).string().null())
                .col(ColumnDef::new(Asset::UnitOfMeasure).string().null())
                .col(ColumnDef::new(Asset::Weight).decimal_len(20, 10).null())
                .col(ColumnDef::new(Asset::Dimensions).string().null())
                .col(ColumnDef::new(Asset::Status).string().not_null())
                .col(ColumnDef::new(Asset::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(Asset::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(Asset::Id).name("pk_assets"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- work_centers ---
        mgr.create_table(
            Table::create()
                .table(WorkCenter::Table)
                .if_not_exists()
                .col(ColumnDef::new(WorkCenter::Id).integer().not_null())
                .col(ColumnDef::new(WorkCenter::Code).string().not_null())
                .col(ColumnDef::new(WorkCenter::Name).string().not_null())
                .col(ColumnDef::new(WorkCenter::Description).string().null())
                .col(ColumnDef::new(WorkCenter::Location).string().null())
                .col(ColumnDef::new(WorkCenter::Capacity).integer().null())
                .col(ColumnDef::new(WorkCenter::IsActive).boolean().not_null().default(true))
                .col(ColumnDef::new(WorkCenter::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(WorkCenter::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(WorkCenter::Id).name("pk_work_centers"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- work_instructions ---
        mgr.create_table(
            Table::create()
                .table(WorkInstruction::Table)
                .if_not_exists()
                .col(ColumnDef::new(WorkInstruction::Id).integer().not_null())
                .col(ColumnDef::new(WorkInstruction::AssetId).integer().null())
                .col(ColumnDef::new(WorkInstruction::ProductId).integer().null())
                .col(ColumnDef::new(WorkInstruction::Version).string().not_null())
                .col(ColumnDef::new(WorkInstruction::Title).string().not_null())
                .col(ColumnDef::new(WorkInstruction::Description).string().null())
                .col(ColumnDef::new(WorkInstruction::Content).string().null())
                .col(ColumnDef::new(WorkInstruction::Status).string().not_null())
                .col(ColumnDef::new(WorkInstruction::CreatedBy).integer().null())
                .col(ColumnDef::new(WorkInstruction::ApprovedBy).integer().null())
                .col(ColumnDef::new(WorkInstruction::ApprovedAt).timestamp().null())
                .col(ColumnDef::new(WorkInstruction::EffectiveDate).date().null())
                .col(ColumnDef::new(WorkInstruction::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(WorkInstruction::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(WorkInstruction::Id).name("pk_work_instructions"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- work_instruction_steps ---
        mgr.create_table(
            Table::create()
                .table(WorkInstructionStep::Table)
                .if_not_exists()
                .col(ColumnDef::new(WorkInstructionStep::Id).integer().not_null())
                .col(ColumnDef::new(WorkInstructionStep::WorkInstructionId).integer().not_null())
                .col(ColumnDef::new(WorkInstructionStep::StepNumber).integer().not_null())
                .col(ColumnDef::new(WorkInstructionStep::Description).string().not_null())
                .col(ColumnDef::new(WorkInstructionStep::RequiredTools).string().null())
                .col(ColumnDef::new(WorkInstructionStep::SafetyPrecautions).string().null())
                .col(ColumnDef::new(WorkInstructionStep::QualityCheckpoints).string().null())
                .col(ColumnDef::new(WorkInstructionStep::EstimatedTime).decimal_len(20, 10).null())
                .col(ColumnDef::new(WorkInstructionStep::SequenceNumber).integer().null())
                .col(ColumnDef::new(WorkInstructionStep::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(WorkInstructionStep::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(WorkInstructionStep::Id).name("pk_work_instruction_steps"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- work_orders ---
        mgr.create_table(
            Table::create()
                .table(WorkOrder::Table)
                .if_not_exists()
                .col(ColumnDef::new(WorkOrder::Id).integer().not_null())
                .col(ColumnDef::new(WorkOrder::WorkOrderNumber).string().not_null())
                .col(ColumnDef::new(WorkOrder::WorkInstructionId).integer().null())
                .col(ColumnDef::new(WorkOrder::WorkCenterId).integer().null())
                .col(ColumnDef::new(WorkOrder::ProductId).integer().null())
                .col(ColumnDef::new(WorkOrder::AssetId).integer().null())
                .col(ColumnDef::new(WorkOrder::Quantity).decimal_len(20, 10).not_null())
                .col(ColumnDef::new(WorkOrder::Priority).string().not_null())
                .col(ColumnDef::new(WorkOrder::Status).string().not_null())
                .col(ColumnDef::new(WorkOrder::PlannedStartDate).date().null())
                .col(ColumnDef::new(WorkOrder::PlannedEndDate).date().null())
                .col(ColumnDef::new(WorkOrder::ActualStartDate).timestamp().null())
                .col(ColumnDef::new(WorkOrder::ActualEndDate).timestamp().null())
                .col(ColumnDef::new(WorkOrder::AssignedTo).integer().null())
                .col(ColumnDef::new(WorkOrder::Notes).string().null())
                .col(ColumnDef::new(WorkOrder::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(WorkOrder::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(WorkOrder::Id).name("pk_work_orders"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- manufacturing_orders ---
        mgr.create_table(
            Table::create()
                .table(ManufacturingOrder::Table)
                .if_not_exists()
                .col(ColumnDef::new(ManufacturingOrder::Id).integer().not_null())
                .col(ColumnDef::new(ManufacturingOrder::MoNumber).string().not_null())
                .col(ColumnDef::new(ManufacturingOrder::WorkOrderId).integer().null())
                .col(ColumnDef::new(ManufacturingOrder::ProductId).integer().null())
                .col(ColumnDef::new(ManufacturingOrder::AssetId).integer().null())
                .col(ColumnDef::new(ManufacturingOrder::Quantity).decimal_len(20, 10).not_null())
                .col(ColumnDef::new(ManufacturingOrder::Status).string().not_null())
                .col(ColumnDef::new(ManufacturingOrder::PlannedStartDate).date().null())
                .col(ColumnDef::new(ManufacturingOrder::PlannedEndDate).date().null())
                .col(ColumnDef::new(ManufacturingOrder::ActualStartDate).timestamp().null())
                .col(ColumnDef::new(ManufacturingOrder::ActualEndDate).timestamp().null())
                .col(ColumnDef::new(ManufacturingOrder::WorkCenterId).integer().null())
                .col(ColumnDef::new(ManufacturingOrder::AssignedTo).integer().null())
                .col(ColumnDef::new(ManufacturingOrder::Notes).string().null())
                .col(ColumnDef::new(ManufacturingOrder::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(ManufacturingOrder::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(ManufacturingOrder::Id).name("pk_manufacturing_orders"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- production_runs ---
        mgr.create_table(
            Table::create()
                .table(ProductionRun::Table)
                .if_not_exists()
                .col(ColumnDef::new(ProductionRun::Id).integer().not_null())
                .col(ColumnDef::new(ProductionRun::ManufacturingOrderId).integer().null())
                .col(ColumnDef::new(ProductionRun::WorkCenterId).integer().null())
                .col(ColumnDef::new(ProductionRun::OperatorId).integer().null())
                .col(ColumnDef::new(ProductionRun::StartTime).timestamp().null())
                .col(ColumnDef::new(ProductionRun::EndTime).timestamp().null())
                .col(ColumnDef::new(ProductionRun::ActualQuantity).decimal_len(20, 10).null())
                .col(ColumnDef::new(ProductionRun::Status).string().not_null())
                .col(ColumnDef::new(ProductionRun::Notes).string().null())
                .col(ColumnDef::new(ProductionRun::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(ProductionRun::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(ProductionRun::Id).name("pk_production_runs"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- purchase_orders ---
        mgr.create_table(
            Table::create()
                .table(PurchaseOrder::Table)
                .if_not_exists()
                .col(ColumnDef::new(PurchaseOrder::Id).integer().not_null())
                .col(ColumnDef::new(PurchaseOrder::PoNumber).string().not_null())
                .col(ColumnDef::new(PurchaseOrder::SupplierName).string().not_null())
                .col(ColumnDef::new(PurchaseOrder::SupplierId).integer().null())
                .col(ColumnDef::new(PurchaseOrder::OrderDate).date().not_null())
                .col(ColumnDef::new(PurchaseOrder::DeliveryDate).date().null())
                .col(ColumnDef::new(PurchaseOrder::Status).string().not_null())
                .col(ColumnDef::new(PurchaseOrder::TotalAmount).decimal_len(20, 10).null())
                .col(ColumnDef::new(PurchaseOrder::Currency).string().not_null().default("USD"))
                .col(ColumnDef::new(PurchaseOrder::Notes).string().null())
                .col(ColumnDef::new(PurchaseOrder::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(PurchaseOrder::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(PurchaseOrder::Id).name("pk_purchase_orders"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- purchase_order_items ---
        mgr.create_table(
            Table::create()
                .table(PurchaseOrderItem::Table)
                .if_not_exists()
                .col(ColumnDef::new(PurchaseOrderItem::Id).integer().not_null())
                .col(ColumnDef::new(PurchaseOrderItem::PurchaseOrderId).integer().not_null())
                .col(ColumnDef::new(PurchaseOrderItem::AssetId).integer().null())
                .col(ColumnDef::new(PurchaseOrderItem::ProductId).integer().null())
                .col(ColumnDef::new(PurchaseOrderItem::Quantity).decimal_len(20, 10).not_null())
                .col(ColumnDef::new(PurchaseOrderItem::UnitPrice).decimal_len(20, 10).not_null())
                .col(ColumnDef::new(PurchaseOrderItem::TotalPrice).decimal_len(20, 10).not_null())
                .col(ColumnDef::new(PurchaseOrderItem::DeliveryDate).date().null())
                .col(ColumnDef::new(PurchaseOrderItem::Notes).string().null())
                .primary_key(Index::create().col(PurchaseOrderItem::Id).name("pk_purchase_order_items"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- mboms ---
        mgr.create_table(
            Table::create()
                .table(Mbom::Table)
                .if_not_exists()
                .col(ColumnDef::new(Mbom::Id).integer().not_null())
                .col(ColumnDef::new(Mbom::AssetId).integer().null())
                .col(ColumnDef::new(Mbom::ProductId).integer().null())
                .col(ColumnDef::new(Mbom::Version).string().not_null())
                .col(ColumnDef::new(Mbom::Description).string().null())
                .col(ColumnDef::new(Mbom::EffectiveDate).date().null())
                .col(ColumnDef::new(Mbom::Status).string().not_null())
                .col(ColumnDef::new(Mbom::CreatedBy).integer().null())
                .col(ColumnDef::new(Mbom::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(Mbom::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(Mbom::Id).name("pk_mboms"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- mbom_items ---
        mgr.create_table(
            Table::create()
                .table(MbomItem::Table)
                .if_not_exists()
                .col(ColumnDef::new(MbomItem::Id).integer().not_null())
                .col(ColumnDef::new(MbomItem::MbomId).integer().not_null())
                .col(ColumnDef::new(MbomItem::ComponentAssetId).integer().null())
                .col(ColumnDef::new(MbomItem::Quantity).decimal_len(20, 10).not_null())
                .col(ColumnDef::new(MbomItem::UnitOfMeasure).string().null())
                .col(ColumnDef::new(MbomItem::BomLevel).integer().not_null())
                .col(ColumnDef::new(MbomItem::SequenceNumber).integer().null())
                .col(ColumnDef::new(MbomItem::Notes).string().null())
                .primary_key(Index::create().col(MbomItem::Id).name("pk_mbom_items"))
                .to_owned()
                .into(),
        )
        .await?;

        // --- quality_control_records ---
        mgr.create_table(
            Table::create()
                .table(QualityControlRecord::Table)
                .if_not_exists()
                .col(ColumnDef::new(QualityControlRecord::Id).integer().not_null())
                .col(ColumnDef::new(QualityControlRecord::ProductionRunId).integer().null())
                .col(ColumnDef::new(QualityControlRecord::AssetId).integer().null())
                .col(ColumnDef::new(QualityControlRecord::ProductId).integer().null())
                .col(ColumnDef::new(QualityControlRecord::SupplierId).integer().null())
                .col(ColumnDef::new(QualityControlRecord::InspectionDate).date().not_null())
                .col(ColumnDef::new(QualityControlRecord::InspectorId).integer().null())
                .col(ColumnDef::new(QualityControlRecord::Status).string().not_null())
                .col(ColumnDef::new(QualityControlRecord::Findings).string().null())
                .col(ColumnDef::new(QualityControlRecord::CorrectiveActions).string().null())
                .col(ColumnDef::new(QualityControlRecord::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .col(ColumnDef::new(QualityControlRecord::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                .primary_key(Index::create().col(QualityControlRecord::Id).name("pk_quality_control_records"))
                .to_owned()
                .into(),
        )
        .await?;

        Ok(())
    }

    async fn do_down(&self, mgr: &SchemaManager<'_>) -> Result<(), DbErr> {

        mgr.drop_table(Table::drop().table(QualityControlRecord::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(MbomItem::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(Mbom::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(PurchaseOrderItem::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(PurchaseOrder::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(ProductionRun::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(ManufacturingOrder::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(WorkOrder::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(WorkInstructionStep::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(WorkInstruction::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(WorkCenter::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(Asset::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(Supplier::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(Product::Table).if_exists().to_owned().into()).await?;
        mgr.drop_table(Table::drop().table(User::Table).if_exists().to_owned().into()).await?;

        Ok(())
    }
}

/// ── Table: users ───────────────────────────────────────────────────────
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

/// ── Table: products ────────────────────────────────────────────────────
#[derive(Iden)]
enum Product {
    #[iden = "products"]
    Table,
    Id,
    Name,
    Description,
    ProductCode,
    Category,
    Status,
    CreatedBy,
    ModifiedBy,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: suppliers ───────────────────────────────────────────────────
#[derive(Iden)]
enum Supplier {
    #[iden = "suppliers"]
    Table,
    Id,
    Name,
    ContactPerson,
    Email,
    Phone,
    Address,
    City,
    State,
    ZipCode,
    Country,
    Status,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: assets ──────────────────────────────────────────────────────
#[derive(Iden)]
enum Asset {
    #[iden = "assets"]
    Table,
    Id,
    AssetCode,
    Name,
    ProductId,
    Description,
    Category,
    UnitOfMeasure,
    Weight,
    Dimensions,
    Status,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: work_centers ────────────────────────────────────────────────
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

/// ── Table: work_instructions ──────────────────────────────────────────
#[derive(Iden)]
enum WorkInstruction {
    #[iden = "work_instructions"]
    Table,
    Id,
    AssetId,
    ProductId,
    Version,
    Title,
    Description,
    Content,
    Status,
    CreatedBy,
    ApprovedBy,
    ApprovedAt,
    EffectiveDate,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: work_instruction_steps ─────────────────────────────────────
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

/// ── Table: work_orders ────────────────────────────────────────────────
#[derive(Iden)]
enum WorkOrder {
    #[iden = "work_orders"]
    Table,
    Id,
    WorkOrderNumber,
    WorkInstructionId,
    WorkCenterId,
    ProductId,
    AssetId,
    Quantity,
    Priority,
    Status,
    PlannedStartDate,
    PlannedEndDate,
    ActualStartDate,
    ActualEndDate,
    AssignedTo,
    Notes,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: manufacturing_orders ───────────────────────────────────────
#[derive(Iden)]
enum ManufacturingOrder {
    #[iden = "manufacturing_orders"]
    Table,
    Id,
    MoNumber,
    WorkOrderId,
    ProductId,
    AssetId,
    Quantity,
    Status,
    PlannedStartDate,
    PlannedEndDate,
    ActualStartDate,
    ActualEndDate,
    WorkCenterId,
    AssignedTo,
    Notes,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: production_runs ────────────────────────────────────────────
#[derive(Iden)]
enum ProductionRun {
    #[iden = "production_runs"]
    Table,
    Id,
    ManufacturingOrderId,
    WorkCenterId,
    OperatorId,
    StartTime,
    EndTime,
    ActualQuantity,
    Status,
    Notes,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: purchase_orders ────────────────────────────────────────────
#[derive(Iden)]
enum PurchaseOrder {
    #[iden = "purchase_orders"]
    Table,
    Id,
    PoNumber,
    SupplierName,
    SupplierId,
    OrderDate,
    DeliveryDate,
    Status,
    TotalAmount,
    Currency,
    Notes,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: purchase_order_items ────────────────────────────────────────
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

/// ── Table: mboms ───────────────────────────────────────────────────────
#[derive(Iden)]
enum Mbom {
    #[iden = "mboms"]
    Table,
    Id,
    AssetId,
    ProductId,
    Version,
    Description,
    EffectiveDate,
    Status,
    CreatedBy,
    CreatedAt,
    UpdatedAt,
}

/// ── Table: mbom_items ──────────────────────────────────────────────────
#[derive(Iden)]
enum MbomItem {
    #[iden = "mbom_items"]
    Table,
    Id,
    MbomId,
    ComponentAssetId,
    Quantity,
    UnitOfMeasure,
    BomLevel,
    SequenceNumber,
    Notes,
}

/// ── Table: quality_control_records ─────────────────────────────────────
#[derive(Iden)]
enum QualityControlRecord {
    #[iden = "quality_control_records"]
    Table,
    Id,
    ProductionRunId,
    AssetId,
    ProductId,
    SupplierId,
    InspectionDate,
    InspectorId,
    Status,
    Findings,
    CorrectiveActions,
    CreatedAt,
    UpdatedAt,
}
