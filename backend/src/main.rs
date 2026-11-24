use actix_web::{App, HttpServer, web};
use crucible_backend::server;
use std::env;
use actix_web::middleware::Logger;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());

    let pool = server::init_pool().await.unwrap();

    HttpServer::new(move || {
        let db: sea_orm::DatabaseConnection = pool.clone().into();
        App::new()
            .app_data(web::Data::new(db))
            .wrap(Logger::default())
            .configure(server::config)
    })
    .bind(format!("0.0.0.0:{}", port))?
    .run()
    .await
}
