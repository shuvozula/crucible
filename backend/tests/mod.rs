//! Module for organizing all tests in the backend

#[cfg(test)]
mod common;

#[cfg(test)]
mod services {
    // Import individual service tests
    mod purchase_orders_service_test;
    mod purchase_order_items_service_test;
    mod assets_service_test;
    mod work_centers_service_test;
    mod work_orders_service_test;
    mod manufacturing_orders_service_test;
    mod xboms_service_test;
    mod xbom_items_service_test;
    mod production_runs_service_test;
    mod users_service_test;
    mod products_service_test;
    mod suppliers_service_test;
    mod unit_of_measures_service_test;
    mod vendors_service_test;
    mod inventory_service_test;
    mod inventory_items_service_test;
    mod work_stations_service_test;
    mod seed_invariant_test;
}

// Import API tests
#[cfg(test)]
mod api {
    mod assets_api_test;
    mod cages_api_test;
    mod equipment_api_test;
    mod inventory_api_test;
    mod inventory_items_api_test;
    mod inventory_lots_api_test;
    mod tools_api_test;
    mod work_instructions_api_test;
    mod work_orders_api_test;
    mod work_stations_api_test;
}
