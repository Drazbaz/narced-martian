use axum::Router;

use crate::state::AppState;

pub mod index;
pub mod healthcheck;

pub fn router() -> Router<AppState> {
    Router::new()
    .merge(healthcheck::router())
}