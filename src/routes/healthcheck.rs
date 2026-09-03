use axum::{Router, http::StatusCode, routing::get};

use crate::state::AppState;

async fn healthcheck_handler() -> StatusCode {
    StatusCode::OK
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/healthcheck",  get(healthcheck_handler))
}