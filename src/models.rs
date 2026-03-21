use std::sync::Arc;

use crate::service::Service;
use tera::Tera;
pub struct AppState {
    pub service: Arc<Service>,
    pub tera: Tera,
}
