use crate::models::reference_designators::{ActiveModel, Entity as RefDesignator, Model as RefDesignatorModel, Column};
use sea_orm::*;

/// Retrieves all reference designators from the database, ordered by designator code.
pub async fn get_all_reference_designators(db: &DatabaseConnection) -> Result<Vec<RefDesignatorModel>, DbErr> {
    RefDesignator::find()
        .order_by(Column::DesignatorCode, sea_orm::Order::Asc)
        .all(db)
        .await
}

/// Retrieves a reference designator by ID from the database.
pub async fn get_reference_designator_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<RefDesignatorModel>, DbErr> {
    RefDesignator::find_by_id(id).one(db).await
}

/// Retrieves all reference designators filtered by category.
pub async fn get_reference_designators_by_category(db: &DatabaseConnection, category: &str) -> Result<Vec<RefDesignatorModel>, DbErr> {
    RefDesignator::find()
        .filter(Column::Category.eq(category))
        .order_by(Column::DesignatorCode, sea_orm::Order::Asc)
        .all(db)
        .await
}

/// Retrieves unique categories from the reference designators table.
pub async fn get_unique_categories(db: &DatabaseConnection) -> Result<Vec<String>, DbErr> {
    let categories: Vec<String> = RefDesignator::find()
        .column(Column::Category)
        .distinct()
        .order_by(Column::Category, sea_orm::Order::Asc)
        .all(db)
        .await?
        .into_iter()
        .map(|d| d.category)
        .collect();
    Ok(categories)
}

/// Creates a new reference designator in the database.
pub async fn create_reference_designator(db: &DatabaseConnection, data: &ActiveModel) -> Result<RefDesignatorModel, DbErr> {
    data.clone().insert(db).await
}
