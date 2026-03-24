use actix_web::{HttpResponse, Responder, delete, get, post, put, web};
use serde_json::Value;

use crate::{
    models::AppState,
    service::{Error, NewTag, NewTrack, TagUpdate},
};
use pagination::PaginationRequest;

impl From<Error> for HttpResponse {
    fn from(_value: Error) -> Self {
        HttpResponse::InternalServerError().finish()
    }
}

#[get("/containers")]
async fn list_containers(
    data: web::Data<AppState>,
    pagination: PaginationRequest,
) -> impl Responder {
    let res = match data.service.list_containers(pagination).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error in listing containers: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };
    HttpResponse::Ok().json(res)
}

#[post("/containers")]
async fn create_container(data: web::Data<AppState>, body: web::Json<Value>) -> impl Responder {
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let res = data.service.create_container(name).await.unwrap();
    HttpResponse::Created().json(res)
}

#[get("/containers/{cid}")]
async fn get_container(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    match data.service.get_container(&path).await {
        Ok(c) => match c {
            Some(c) => HttpResponse::Ok().json(c),
            None => HttpResponse::NotFound().json(serde_json::json!({"error": "Not found"})),
        },
        Err(e) => e.into(),
    }
}

#[get("/containers/{cid}/tags")]
async fn list_tags(
    data: web::Data<AppState>,
    path: web::Path<String>,
    pagination: PaginationRequest,
) -> impl Responder {
    let tags = data.service.list_tags(&path, pagination).await.unwrap();
    HttpResponse::Ok().json(tags)
}

#[post("/containers/{cid}/tags")]
async fn create_tag(
    data: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<NewTag>,
) -> impl Responder {
    let tag = data
        .service
        .create_tag(path.into_inner(), body.into_inner())
        .await
        .unwrap();

    HttpResponse::Created().json(tag)
}

#[get("/containers/{cid}/config")]
async fn get_config(
    data: web::Data<AppState>,
    path: web::Path<String>,
    pagination: PaginationRequest,
) -> impl Responder {
    let tags = data.service.list_tags(&path, pagination).await.unwrap();

    HttpResponse::Ok()
        .insert_header(("Access-Control-Allow-Origin", "*"))
        .json(tags.items)
}

#[put("/tags/{tid}")]
async fn update_tag(
    data: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<TagUpdate>,
) -> impl Responder {
    let tag = data
        .service
        .update_tag(&path, body.into_inner())
        .await
        .unwrap();

    match tag {
        Some(t) => HttpResponse::Ok().json(t),
        None => HttpResponse::NotFound().json(serde_json::json!({"error": "Not found"})),
    }
}

#[delete("/tags/{tid}")]
async fn delete_tag(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let (deleted, _) = data.service.delete_tag(&path).await.unwrap();

    if deleted {
        HttpResponse::Ok().json(serde_json::json!({"deleted": true}))
    } else {
        HttpResponse::NotFound().json(serde_json::json!({"error": "Not found"}))
    }
}

#[post("/track")]
async fn track(data: web::Data<AppState>, body: web::Json<NewTrack>) -> impl Responder {
    data.service.create_track(body.into_inner()).await;

    HttpResponse::Created()
        .insert_header(("Access-Control-Allow-Origin", "*"))
        .json(serde_json::json!({ "ok": true }))
}

#[get("/tracks")]
async fn list_tracks(
    data: web::Data<AppState>,
    query: web::Query<std::collections::HashMap<String, String>>,
    pagination: PaginationRequest,
) -> impl Responder {
    let cid = query.get("containerId").map(|s| s.as_str());

    let tracks = data.service.list_tracks(cid, pagination).await.unwrap();

    HttpResponse::Ok().json(tracks)
}
