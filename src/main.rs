use std::sync::Arc;

use axum::{Router, http::{HeaderValue, header::CACHE_CONTROL}};
use tokio::net::TcpListener;
use tower_http::{
    compression::{CompressionLayer, predicate::{DefaultPredicate, NotForContentType, Predicate}},
    services::ServeDir,
    set_header::{SetResponseHeader, SetResponseHeaderLayer},
};

use crate::{services::content_loader::load_posts, state::AppState};

mod models;
mod routes;
mod services;
mod state;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Absolute base URL used for canonical links, social tags and the XML sitemap.
    let site_url = std::env::var("SITE_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
    let state = AppState {
        posts: Arc::new(load_posts()?),
        site_url: site_url.trim_end_matches('/').into(),
    };

    let pages = routes::router().layer(SetResponseHeaderLayer::if_not_present(
        CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=300"),
    ));
    let static_files = SetResponseHeader::overriding(
        ServeDir::new("static"),
        CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=86400, stale-while-revalidate=604800"),
    );
    let routes = Router::new()
        .merge(pages)
        .nest_service("/static", static_files)
        // WOFF2 is already compressed.
        .layer(CompressionLayer::new().compress_when(
            DefaultPredicate::new().and(NotForContentType::const_new("font/")),
        ))
        .with_state(state);
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    axum::serve(listener, routes).await?;
    Ok(())
}
