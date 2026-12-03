//! Integration tests for products_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod products_service_tests {
    use super::*;
    use crucible_backend::models::{
        assets, manufacturing_orders, mboms, products, products::ProductStatus,
        purchase_order_items, quality_control_records, work_instructions, work_orders,
    };
    use crucible_backend::services::products_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_products(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = products_service::get_all_products(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_product_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = products_service::get_product_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_product(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `products::Model`
        let now = Utc::now().naive_utc();
        let mut model = products::Model {
            id: 1,
            name: "Test Product".to_string(),
            description: Some("Initial product description".to_string()),
            product_code: "PROD-001".to_string(),
            category: Some("Electronics".to_string()),
            status: ProductStatus::Active,
            created_by: None,
            modified_by: None,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let product = products_service::create_product(db, &active_model)
            .await
            .expect("Failed to create product");
        assert_eq!(product.name, "Test Product");
        assert_eq!(product.product_code, "PROD-001");
        assert_eq!(product.status, ProductStatus::Active);

        // 3. Exercise all 7 `Related` implementations + `Linked` trait in `models/products.rs`
        assert!(product.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(product.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(product.find_related(manufacturing_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(product.find_related(purchase_order_items::Entity).all(db).await.unwrap().is_empty());
        assert!(product.find_related(mboms::Entity).all(db).await.unwrap().is_empty());
        assert!(product.find_related(work_instructions::Entity).all(db).await.unwrap().is_empty());
        assert!(product.find_related(quality_control_records::Entity).all(db).await.unwrap().is_empty());
        assert!(product.find_linked(products::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = products_service::get_product_by_id(db, product.id)
            .await
            .expect("Failed to retrieve product");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = product.id;
        model.name = "Updated Product".to_string();
        model.description = Some("Updated product description".to_string());
        model.product_code = "PROD-002".to_string();
        model.category = Some("Hardware".to_string());
        model.status = ProductStatus::Inactive;
        model.created_by = Some(1);
        model.modified_by = Some(1);

        let mut update_active = model.clone().into_active_model();
        update_active.name = ActiveValue::Set(model.name);
        update_active.description = ActiveValue::Set(model.description);
        update_active.product_code = ActiveValue::Set(model.product_code);
        update_active.category = ActiveValue::Set(model.category);
        update_active.status = ActiveValue::Set(model.status);
        update_active.created_by = ActiveValue::Set(model.created_by);
        update_active.modified_by = ActiveValue::Set(model.modified_by);

        let updated = products_service::update_product(db, product.id, &update_active)
            .await
            .expect("Failed to update product");
        assert!(updated.is_some());
        let updated_product = updated.unwrap();
        assert_eq!(updated_product.name, "Updated Product");
        assert_eq!(updated_product.product_code, "PROD-002");
        assert_eq!(updated_product.status, ProductStatus::Inactive);

        // 6. Test edge case: update with empty strings
        model.name = "".to_string();
        model.description = Some("".to_string());
        model.product_code = "".to_string();
        model.category = Some("Hardware".to_string());
        model.status = ProductStatus::Active;

        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.name = ActiveValue::Set(model.name);
        update_active_empty.description = ActiveValue::Set(model.description);
        update_active_empty.product_code = ActiveValue::Set(model.product_code);

        let updated_empty = products_service::update_product(db, product.id, &update_active_empty)
            .await
            .expect("Failed to update with empty strings");
        assert!(updated_empty.is_some());
        let updated_empty_product = updated_empty.unwrap();
        assert_eq!(updated_empty_product.name, "");
        assert_eq!(updated_empty_product.description, Some("".to_string()));
        assert_eq!(updated_empty_product.product_code, "");

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = products_service::update_product(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 8. Delete the product
        let deleted = products_service::delete_product(db, product.id)
            .await
            .expect("Failed to delete product");
        assert!(deleted);
    }
}
