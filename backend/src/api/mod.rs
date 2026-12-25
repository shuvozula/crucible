use actix_web::web;

pub mod users;
pub mod assets;
pub mod work_centers;
pub mod work_orders;
pub mod work_instructions;
pub mod manufacturing_orders;
pub mod purchase_orders;
pub mod purchase_order_items;
pub mod xboms;
pub mod xbom_items;
pub mod production_runs;
pub mod unit_of_measures;
pub mod vendors;
pub mod reference_designators;
pub mod asset_versions;
pub mod mcmaster;
pub mod inventory;
pub mod inventory_items;
pub mod cages;
pub mod inventory_lots;
pub mod work_stations;
pub mod tools;
pub mod equipment;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.configure(users::config)
        .configure(assets::config)
        .configure(work_centers::config)
        .configure(work_orders::config)
        .configure(manufacturing_orders::config)
        .configure(purchase_orders::config)
        .configure(purchase_order_items::config)
        .configure(xboms::config)
        .configure(xbom_items::config)
        .configure(production_runs::config)
        .configure(unit_of_measures::config)
        .configure(vendors::config)
        .configure(reference_designators::config)
        .configure(asset_versions::config)
        .configure(mcmaster::config)
        .configure(inventory::config)
        .configure(inventory_items::config)
        .configure(cages::config)
        .configure(inventory_lots::config)
        .configure(work_stations::config)
        .configure(work_instructions::config)
        .configure(tools::config)
        .configure(equipment::config);
}
