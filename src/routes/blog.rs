use askama::Template;
use axum::{Router, extract::{Path, State}, http::StatusCode, routing::get};

use crate::{models::blog_post::BlogPost, routes::{ActivePath, HtmlTemplate}, state::AppState};

#[derive(Debug, Template)]
#[template(path="pages/post.html")]
pub struct  PostTemplate {
    post: BlogPost,
    current_path: ActivePath
}

async fn post_handler(
    Path(slug): Path<String>,
    State(state): State<AppState>,
) -> Result<HtmlTemplate<PostTemplate>, StatusCode> {
    let post = state
        .posts
        .iter()
        .find(|p| p.slug == slug)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(HtmlTemplate(PostTemplate {
        post,
        current_path: ActivePath::Home
    }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/blog/{slug}", get(post_handler))
}