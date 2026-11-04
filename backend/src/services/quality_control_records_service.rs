use crate::models::quality_control_records::{ActiveModel, Entity as QualityControlRecord, Model as QualityControlRecordModel, Column};
use sea_orm::*;

/**
Retrieves all quality control records from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<QualityControlRecordModel>>` - Vector of all quality control records or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_quality_control_records(db: &DatabaseConnection) -> Result<Vec<QualityControlRecordModel>, DbErr> {
    QualityControlRecord::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a quality control record by ID from the database

# Args
* `db` - Database connection
* `id` - Quality control record ID to retrieve

# Returns
* `Result<Option<QualityControlRecordModel>>` - Quality control record if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_quality_control_record_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<QualityControlRecordModel>, DbErr> {
    QualityControlRecord::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new quality control record in the database

# Args
* `db` - Database connection
* `quality_control_records_data` - Data for creating a new quality control record

# Returns
* `Result<QualityControlRecordModel>` - The created quality control record or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_quality_control_record(db: &DatabaseConnection, quality_control_records_data: &ActiveModel) -> Result<QualityControlRecordModel, DbErr> {
    quality_control_records_data.clone().insert(db).await
}

/**
Updates an existing quality control record in the database

# Args
* `db` - Database connection
* `id` - Quality control record ID to update
* `quality_control_records_data` - Data for updating the quality control record

# Returns
* `Result<Option<QualityControlRecordModel>>` - Updated quality control record if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_quality_control_record(db: &DatabaseConnection, id: i32, quality_control_records_data: &ActiveModel) -> Result<Option<QualityControlRecordModel>, DbErr> {
    let quality_control_record = QualityControlRecord::find_by_id(id).one(db).await?;

    if let Some(quality_control_record) = quality_control_record {
        // Update the existing quality control record
        let mut quality_control_record_model: ActiveModel = quality_control_record.into();

        if let ActiveValue::Set(production_run_id) = &quality_control_records_data.production_run_id {
            quality_control_record_model.production_run_id = ActiveValue::Set(production_run_id.clone());
        }
        if let ActiveValue::Set(asset_id) = &quality_control_records_data.asset_id {
            quality_control_record_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(product_id) = &quality_control_records_data.product_id {
            quality_control_record_model.product_id = ActiveValue::Set(product_id.clone());
        }
        if let ActiveValue::Set(supplier_id) = &quality_control_records_data.supplier_id {
            quality_control_record_model.supplier_id = ActiveValue::Set(supplier_id.clone());
        }
        if let ActiveValue::Set(inspection_date) = &quality_control_records_data.inspection_date {
            quality_control_record_model.inspection_date = ActiveValue::Set(inspection_date.clone());
        }
        if let ActiveValue::Set(inspector_id) = &quality_control_records_data.inspector_id {
            quality_control_record_model.inspector_id = ActiveValue::Set(inspector_id.clone());
        }
        if let ActiveValue::Set(status) = &quality_control_records_data.status {
            quality_control_record_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(findings) = &quality_control_records_data.findings {
            quality_control_record_model.findings = ActiveValue::Set(findings.clone());
        }
        if let ActiveValue::Set(corrective_actions) = &quality_control_records_data.corrective_actions {
            quality_control_record_model.corrective_actions = ActiveValue::Set(corrective_actions.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        quality_control_record_model.updated_at = ActiveValue::Set(now);

        let updated = quality_control_record_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a quality control record from the database

# Args
* `db` - Database connection
* `id` - Quality control record ID to delete

# Returns
* `Result<bool>` - True if the quality control record was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_quality_control_record(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = QualityControlRecord::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
