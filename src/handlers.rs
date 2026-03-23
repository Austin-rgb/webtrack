use std::future::{Ready, ready};

use actix_web::{
    Error, FromRequest, HttpResponse, Responder, delete, get, post, put,
    web::{self, Query},
};
use serde::Deserialize;
use serde_json::Value;

use crate::{
    models::AppState,
    pagination::PaginationRequest,
    service::{NewTag, NewTrack, TagUpdate},
};

#[derive(Deserialize)]
struct SafePaginationRequest {
    page: Option<String>,
    limit: Option<String>,
}

impl FromRequest for PaginationRequest {
    type Error = Error;

    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(
        req: &actix_web::HttpRequest,
        payload: &mut actix_web::dev::Payload,
    ) -> Self::Future {
        let safe_pagination_request: Query<SafePaginationRequest> =
            Query::from_query(req.query_string()).unwrap();

        let spg = safe_pagination_request.into_inner();
        let limit = if let Some(limit) = spg.limit {
            match limit.parse::<u32>() {
                Ok(v) => {
                    if v < 1000 {
                        v
                    } else {
                        1000
                    }
                }
                Err(_) => 100,
            }
        } else {
            100
        };
        let page = if let Some(limit) = spg.page {
            match limit.parse::<u32>() {
                Ok(v) => v,
                Err(_) => 0,
            }
        } else {
            0
        };
        ready(Ok(Self { limit, page }))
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
    HttpResponse::Ok().json(res.0)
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
async fn list_tags(
    data: web::Data<AppState>,
    path: web::Path<String>,
    pagination: PaginationRequest,
) -> impl Responder {
    let tags = data.service.list_tags(&path, pagination).await.unwrap();
    HttpResponse::Ok().json(tags.0)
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
        .json(tags.0)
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

    HttpResponse::Ok().json(tracks.0)
}
