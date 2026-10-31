mod server;

use actix_web::{App, HttpServer, web};
use std::env;
use sqlx::PgPool;
use actix_web::middleware::Logger;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());

    // Initialize the database pool
    let pool = server::init_pool().await.unwrap();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .configure(server::config)
    })
    .bind(format!("127.0.0.1:{}", port))?
    .run()
    .await
}
