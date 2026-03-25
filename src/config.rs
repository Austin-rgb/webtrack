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
