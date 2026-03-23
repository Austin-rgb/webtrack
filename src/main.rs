use actix_web::{App, HttpServer, web};
use tera::Tera;

use crate::{models::AppState, service::Service};
mod admin_handlers;
mod config;
mod handlers;
mod models;
mod pagination;
mod service;
use crate::config::{admin_routes, api_routes};
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = sqlx::SqlitePool::connect("sqlite:database.db/?mode=rwc")
        .await
        .expect("DB connect failed");

    let service = Service::new(pool);
    service.clone().start_worker();

    let tera = Tera::new("templates/**/*").unwrap();

    let state = web::Data::new(AppState { service, tera });

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .configure(api_routes)
            .configure(admin_routes)
    })
    .bind(("0.0.0.0", 5000))?
    .run()
    .await
}
