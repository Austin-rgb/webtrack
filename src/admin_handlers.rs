use actix_web::{HttpResponse, Responder, web};
use std::collections::HashMap;
use tera::Context;

use crate::models::AppState;
use pagination::{PaginationContext, PaginationRequest};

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

pub async fn admin_container(
    data: web::Data<AppState>,
    path: web::Path<String>,
    pagination: PaginationRequest,
) -> impl Responder {
    let cid = path.into_inner();

    let container = data.service.get_container(&cid).await.unwrap();
    if container.is_none() {
        return HttpResponse::NotFound().body("Not found");
    }

    let tags = data.service.list_tags(&cid, pagination).await.unwrap();

    let mut ctx = Context::new();
    ctx.insert("container", &container);
    ctx.insert("tags", &tags.0);

    let body = data.tera.render("container.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}

pub async fn admin_index(
    data: web::Data<AppState>,
    pagination: PaginationRequest,
) -> impl Responder {
    let containers = data.service.list_containers(pagination).await.unwrap();

    let mut ctx = Context::new();
    ctx.insert("containers", &containers.0);

    let body = data.tera.render("index.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}

pub async fn admin_tracks(
    data: web::Data<AppState>,
    query: web::Query<HashMap<String, String>>,
    pagination: PaginationRequest,
) -> impl Responder {
    let cid = query.get("containerId").map(|s| s.as_str());

    let tracks = match data.service.list_tracks(cid, pagination.clone()).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error getting tracks: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let containers = match data.service.list_containers(pagination).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error getting containers: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let mut ctx = Context::new();
    let pagination_ctx = PaginationContext::new(tracks.1);
    ctx.insert("tracks", &tracks.0);
    ctx.insert("containers", &containers.0);
    ctx.insert("selected", &cid);
    ctx.insert("pagination", &pagination_ctx);

    let body = data.tera.render("tracks.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}
