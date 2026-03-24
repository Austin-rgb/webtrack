use crate::admin_handlers::{
    admin_container, admin_create_container, admin_create_tag, admin_index, admin_snippet,
    admin_tracks, test_page,
};
use crate::handlers::{
    create_container, create_tag, delete_tag, get_config, get_container, list_containers,
    list_tags, list_tracks, track, update_tag,
};
use actix_web::web;

pub fn api_routes(cfg: &mut web::ServiceConfig) {
    cfg
        // containers
        .service(list_containers)
        .service(create_container)
        .service(get_container)
        // tags
        .service(list_tags)
        .service(create_tag)
        .service(update_tag)
        .service(delete_tag)
        // config
        .service(get_config)
        // tracking
        .service(track)
        .service(list_tracks);
}

pub fn admin_routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/", web::get().to(admin_index))
        .route(
            "/admin/containers/new",
            web::post().to(admin_create_container),
        )
        .route("/admin/containers/{cid}", web::get().to(admin_container))
        .route(
            "/admin/containers/{cid}/tags/new",
            web::post().to(admin_create_tag),
        )
        .route("/admin/tracks", web::get().to(admin_tracks))
        .route(
            "/admin/containers/{cid}/snippet",
            web::get().to(admin_snippet),
        )
        .route("/test-page/{cid}", web::get().to(test_page));
}
