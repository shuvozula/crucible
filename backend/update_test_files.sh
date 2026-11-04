#!/bin/bash

# Update all service test files to use sea_orm::DatabaseConnection instead of sqlx::PgPool

echo "Updating service test files..."

for file in tests/services/*_service_test.rs; do
    if [ -f "$file" ]; then
        echo "Processing $file"

        # Replace the import line
        sed -i '' 's/use sqlx::PgPool;/use sea_orm::DatabaseConnection;/' "$file"

        # Replace the parameter type
        sed -i '' 's/#[future] db_fixture::db_pool: PgPool/#[future] db_fixture::db_pool: &\'static DatabaseConnection/' "$file"
    fi
done

echo "All service test files updated!"