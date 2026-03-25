use crate::{models::AppState, service::Service};
use actix_files::Files;
use actix_web::{App, HttpServer, web};
mod config;
mod handlers;
mod models;
mod service;
use crate::config::api_routes;
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = sqlx::SqlitePool::connect("sqlite:database.db/?mode=rwc")
        .await
        .expect("DB connect failed");

    let service = Service::new(pool);
    service.clone().start_worker();

    let state = web::Data::new(AppState { service });

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .configure(api_routes)
            .service(Files::new("", "./frontend").index_file("index.html"))
    })
    .bind(("0.0.0.0", 5000))?
    .run()
    .await
}
