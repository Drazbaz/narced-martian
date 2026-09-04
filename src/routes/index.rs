use std::sync::Arc;

use askama::Template;
use axum::{Router, extract::State, routing::get};

use crate::{models::blog_post::BlogPost, routes::HtmlTemplate, state::AppState};

#[derive(Debug, Template)]
#[template(path="pages/index.html")]
pub struct IndexTemplate {
    pub posts: Vec<BlogPost>
}

pub async fn index_handler(
    State(state): State<AppState>,
) -> HtmlTemplate<IndexTemplate> {
    HtmlTemplate(IndexTemplate {
        posts: state.posts.to_vec(),
    })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index_handler))
}