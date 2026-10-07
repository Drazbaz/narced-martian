use axum::{Router, http::{StatusCode, header::CACHE_CONTROL}, routing::get};

use crate::state::AppState;

async fn healthcheck_handler() -> ([(axum::http::HeaderName, &'static str); 1], StatusCode) {
    ([(CACHE_CONTROL, "no-store")], StatusCode::OK)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/healthcheck",  get(healthcheck_handler))
}