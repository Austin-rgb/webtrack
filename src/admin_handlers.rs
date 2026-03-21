use actix_web::{HttpResponse, Responder, web};
use serde_json::Value;
use std::collections::HashMap;
use tera::Context;

use crate::models::AppState;

pub async fn admin_create_container(
    data: web::Data<AppState>,
    form: web::Form<HashMap<String, String>>,
) -> impl Responder {
    let name = form.get("name").cloned();
    data.service.create_container(name).await.unwrap();

    HttpResponse::Found()
        .insert_header(("Location", "/"))
        .finish()
}

pub async fn admin_container(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let cid = path.into_inner();

    let container = data.service.get_container(&cid).await.unwrap();
    if container.is_none() {
        return HttpResponse::NotFound().body("Not found");
    }

    let tags = data.service.list_tags(&cid).await.unwrap();

    let mut ctx = Context::new();
    ctx.insert("container", &container);
    ctx.insert("tags", &tags);

    let body = data.tera.render("container.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}

pub async fn admin_index(data: web::Data<AppState>) -> impl Responder {
    let containers = data.service.list_containers().await.unwrap();

    let mut ctx = Context::new();
    ctx.insert("containers", &containers);

    let body = data.tera.render("index.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}

pub async fn admin_tracks(
    data: web::Data<AppState>,
    query: web::Query<HashMap<String, String>>,
) -> impl Responder {
    let cid = query.get("containerId").map(|s| s.as_str());

    let mut tracks = data.service.list_tracks(cid).await.unwrap();
    tracks.reverse();

    let containers = data.service.list_containers().await.unwrap();

    let mut ctx = Context::new();
    ctx.insert("tracks", &tracks);
    ctx.insert("containers", &containers);
    ctx.insert("selected", &cid);

    let body = data.tera.render("tracks.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}
