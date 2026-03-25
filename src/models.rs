use std::sync::Arc;

use crate::service::Service;
pub struct AppState {
    pub service: Arc<Service>,
}
