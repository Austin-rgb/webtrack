use actix_web::{HttpResponse, Responder, delete, get, post, put, web};
use serde_json::Value;

use crate::models::AppState;

#[get("/containers")]
async fn list_containers(data: web::Data<AppState>) -> impl Responder {
    let res = data.service.list_containers().await;
    HttpResponse::Ok().json(res.unwrap())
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
        Err(e) => {
            eprintln!("Errror in getting container: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[get("/containers/{cid}/tags")]
async fn list_tags(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let tags = data.service.list_tags(&path).await.unwrap();
    HttpResponse::Ok().json(tags)
}

#[post("/containers/{cid}/tags")]
async fn create_tag(
    data: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<Value>,
) -> impl Responder {
    let tag = data
        .service
        .create_tag(
            path.into_inner(),
            body.get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            body.get("event")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            body.get("conditions").cloned(),
            body.get("action").cloned(),
        )
        .await
        .unwrap();

    HttpResponse::Created().json(tag)
}

#[get("/containers/{cid}/config")]
async fn get_config(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let tags = data.service.list_tags(&path).await.unwrap();

    HttpResponse::Ok()
        .insert_header(("Access-Control-Allow-Origin", "*"))
        .json(serde_json::json!({ "tags": tags }))
}

#[put("/tags/{tid}")]
async fn update_tag(
    data: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<Value>,
) -> impl Responder {
    let tag = data
        .service
        .update_tag(
            &path,
            body.get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            body.get("event")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            body.get("conditions").cloned(),
            body.get("action").cloned(),
        )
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
async fn track(data: web::Data<AppState>, body: web::Json<Value>) -> impl Responder {
    data.service.create_track(body.into_inner()).await;

    HttpResponse::Created()
        .insert_header(("Access-Control-Allow-Origin", "*"))
        .json(serde_json::json!({ "ok": true }))
}

#[get("/tracks")]
async fn list_tracks(
    data: web::Data<AppState>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let cid = query.get("containerId").map(|s| s.as_str());

    let mut tracks = data.service.list_tracks(cid).await.unwrap();
    tracks.reverse();

    HttpResponse::Ok().json(tracks)
}
