#[macro_use]
extern crate rocket;

use rust_api_tutorial::config::{AppConfig, database::DatabaseConfig};
use rust_api_tutorial::repositories::{UserRepository, ProductRepository};
use rust_api_tutorial::services::{UserService, ProductService};
use rust_api_tutorial::routes;
use std::sync::Arc;

#[rocket::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logger
    env_logger::init();

    log::info!("Starting Rust API Tutorial...");

    // Load configuration from environment
    let app_config = AppConfig::from_env();
    log::info!("Configuration loaded");

    // Initialize database connections
    let db_config = DatabaseConfig::new(&app_config).await?;
    log::info!("Database connections initialized");

    // Determine which database to use
    let use_mongodb = app_config.default_database == "mongodb";
    log::info!("Using database: {}", app_config.default_database);

    // Initialize repositories
    let user_repository = Arc::new(UserRepository::new(
        db_config.sqlite_pool.clone(),
        db_config.mongodb.clone(),
    ));

    let product_repository = Arc::new(ProductRepository::new(
        db_config.sqlite_pool.clone(),
        db_config.mongodb.clone(),
    ));

    // Initialize services
    let user_service = Arc::new(UserService::new(user_repository, use_mongodb));
    let product_service = Arc::new(ProductService::new(product_repository, use_mongodb));

    log::info!("Services initialized");

    // Build and launch Rocket application
    let rocket = rocket::build()
        .manage(user_service)
        .manage(product_service)
        .mount("/api/v1", routes![
            routes::health_check,
            routes::create_user,
            routes::get_user,
            routes::list_users,
            routes::update_user,
            routes::delete_user,
            routes::create_product,
            routes::get_product,
            routes::list_products,
            routes::update_product,
            routes::delete_product,
        ]);

    log::info!("Rocket server starting...");

    rocket.launch().await?;

    Ok(())
}
