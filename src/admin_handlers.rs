use actix_web::{HttpResponse, Responder, web};
use std::collections::HashMap;
use tera::Context;

use crate::{models::AppState, service::NewTag};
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

    let tags = match data.service.list_tags(&cid, pagination).await {
        Ok(r) => r,
        Err(e) => return e.into(),
    };

    let mut ctx = Context::new();
    ctx.insert("container", &container);
    ctx.insert("tags", &tags.items);

    let body = data.tera.render("container.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}

pub async fn admin_create_tag(
    data: web::Data<AppState>,
    path: web::Path<String>,
    form: web::Form<NewTag>,
) -> impl Responder {
    let cid = path.into_inner();
    let new_tag = form.into_inner();
    let _ = data.service.create_tag(cid.clone(), new_tag).await;

    HttpResponse::SeeOther()
        .append_header(("Location", format!("/admin/containers/{}", cid)))
        .finish()
}

pub async fn admin_index(
    data: web::Data<AppState>,
    pagination: PaginationRequest,
) -> impl Responder {
    let containers = data.service.list_containers(pagination).await.unwrap();

    let mut ctx = Context::new();
    ctx.insert("containers", &containers.items);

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
    let pagination_ctx = PaginationContext::new(tracks.pagination);
    ctx.insert("tracks", &tracks.items);
    ctx.insert("containers", &containers.items);
    ctx.insert("selected", &cid);
    ctx.insert("pagination", &pagination_ctx);

    let body = data.tera.render("tracks.html", &ctx).unwrap();
    HttpResponse::Ok().body(body)
}

pub async fn admin_snippet(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let cid = path.into_inner();

    if let Some(container) = match data.service.get_container(&cid).await {
        Ok(r) => r,
        Err(e) => return e.into(),
    } {
        let mut ctx = Context::new();
        ctx.insert("container", &container);

        let rendered = data.tera.render("snippet.html", &ctx).unwrap();
        HttpResponse::Ok().body(rendered)
    } else {
        HttpResponse::NotFound().body("Not found")
    }
}

pub async fn test_page(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let cid = path.into_inner();

    if let Some(container) = match data.service.get_container(&cid).await {
        Ok(r) => r,
        Err(e) => return e.into(),
    } {
        let mut ctx = Context::new();
        ctx.insert("container", &container);

        let rendered = data.tera.render("test_page.html", &ctx).unwrap();
        HttpResponse::Ok().body(rendered)
    } else {
        HttpResponse::NotFound().body("Not found")
    }
}
