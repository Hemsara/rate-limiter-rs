use axum::{Router, routing::get};

use crate::routes::health::health_check;

pub fn create_router() -> Router {
    Router::new().route("/health", get(health_check))
}
