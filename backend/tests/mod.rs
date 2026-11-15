//! Module for organizing all tests in the backend

#[cfg(test)]
mod common;

#[cfg(test)]
mod services {
    // Import individual service tests
    mod purchase_orders_service_test;
    mod purchase_order_items_service_test;
    mod work_instructions_service_test;
    mod work_instruction_steps_service_test;
    mod quality_control_records_service_test;
    mod assets_service_test;
    mod work_centers_service_test;
    mod work_orders_service_test;
    mod manufacturing_orders_service_test;
    mod mboms_service_test;
    mod mbom_items_service_test;
    mod production_runs_service_test;
    mod users_service_test;
    mod products_service_test;
    mod suppliers_service_test;
}

// Import API tests
#[cfg(test)]
mod api {
    // No integration test file exists, so we don't import anything here
}
