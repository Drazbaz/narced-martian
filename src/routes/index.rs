use askama::Template;
use axum::{Router, routing::get};

use crate::{routes::HtmlTemplate, state::AppState};

#[derive(Debug, Template)]
#[template(path="pages/index.html")]
struct IndexTemplate;

async fn index_handler() -> HtmlTemplate<IndexTemplate> {
    HtmlTemplate(IndexTemplate)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index_handler))
}