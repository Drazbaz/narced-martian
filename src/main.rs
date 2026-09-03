use std::sync::Arc;

use axum::Router;
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

use crate::{services::content_loader::load_posts, state::AppState};

mod models;
mod routes;
mod services;
mod state;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = AppState {
        posts: Arc::new(load_posts()?),
    };
    let routes = Router::new()
        .merge(routes::router())
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, routes).await?;
    Ok(())
}
