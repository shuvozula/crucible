//! Integration tests for suppliers_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod suppliers_service_tests {
    use super::*;
    use crucible_backend::models::{purchase_orders, suppliers, suppliers::SupplierStatus};
    use crucible_backend::services::suppliers_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_suppliers(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = suppliers_service::get_all_suppliers(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_supplier_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = suppliers_service::get_supplier_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_supplier(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `suppliers::Model`
        let now = Utc::now().naive_utc();
        let mut model = suppliers::Model {
            id: 1,
            name: "Acme Industrial Supply".to_string(),
            contact_person: Some("Jane Doe".to_string()),
            email: Some("jane@://example.com".to_string()),
            phone: Some("555-0100".to_string()),
            address: Some("123 Factory Way".to_string()),
            city: Some("Torrance".to_string()),
            state: Some("CA".to_string()),
            zip_code: Some("90501".to_string()),
            country: Some("USA".to_string()),
            status: SupplierStatus::Active,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let supplier = suppliers_service::create_supplier(db, &active_model)
            .await
            .expect("Failed to create supplier");
        assert_eq!(supplier.name, "Acme Industrial Supply");
        assert_eq!(supplier.status, SupplierStatus::Active);

        // 3. Exercise `Related<purchase_orders::Entity>` in `models/suppliers.rs`
        assert!(supplier.find_related(purchase_orders::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = suppliers_service::get_supplier_by_id(db, supplier.id)
            .await
            .expect("Failed to retrieve supplier");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = supplier.id;
        model.name = "Updated Acme Supply".to_string();
        model.contact_person = Some("John Smith".to_string());
        model.email = Some("john@://example.com".to_string());
        model.phone = Some("555-0199".to_string());
        model.address = Some("456 Commerce Blvd".to_string());
        model.city = Some("Los Angeles".to_string());
        model.state = Some("CA".to_string());
        model.zip_code = Some("90001".to_string());
        model.country = Some("USA".to_string());
        model.status = SupplierStatus::Inactive;

        let mut update_active = model.clone().into_active_model();
        update_active.name = ActiveValue::Set(model.name);
        update_active.contact_person = ActiveValue::Set(model.contact_person);
        update_active.email = ActiveValue::Set(model.email);
        update_active.phone = ActiveValue::Set(model.phone);
        update_active.address = ActiveValue::Set(model.address);
        update_active.city = ActiveValue::Set(model.city);
        update_active.state = ActiveValue::Set(model.state);
        update_active.zip_code = ActiveValue::Set(model.zip_code);
        update_active.country = ActiveValue::Set(model.country);
        update_active.status = ActiveValue::Set(model.status);

        let updated = suppliers_service::update_supplier(db, supplier.id, &update_active)
            .await
            .expect("Failed to update supplier");
        assert!(updated.is_some());
        let updated_supplier = updated.unwrap();
        assert_eq!(updated_supplier.name, "Updated Acme Supply");
        assert_eq!(updated_supplier.status, SupplierStatus::Inactive);

        // 6. Test update on non-existent ID returns Ok(None)
        let missing_update = suppliers_service::update_supplier(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 7. Delete the supplier
        let deleted = suppliers_service::delete_supplier(db, supplier.id)
            .await
            .expect("Failed to delete supplier");
        assert!(deleted);
    }
}
