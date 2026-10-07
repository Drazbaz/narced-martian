use askama::Template;
use axum::{Router, extract::{Path, State}, http::StatusCode, routing::get};

use crate::{models::blog_post::BlogPost, routes::{ActivePath, HtmlTemplate}, state::AppState};

#[derive(Debug)]
pub struct PostLink {
    pub title: String,
    pub slug: String,
}

#[derive(Debug, Template)]
#[template(path="pages/post.html")]
pub struct  PostTemplate {
    post: BlogPost,
    newer: Option<PostLink>,
    older: Option<PostLink>,
    current_path: ActivePath
}

fn link_to(post: &BlogPost) -> PostLink {
    PostLink { title: post.title.clone(), slug: post.slug.clone() }
}

async fn post_handler(
    Path(slug): Path<String>,
    State(state): State<AppState>,
) -> Result<HtmlTemplate<PostTemplate>, StatusCode> {
    let position = state
        .posts
        .iter()
        .position(|p| p.slug == slug)
        .ok_or(StatusCode::NOT_FOUND)?;

    // Posts are sorted newest first
    let newer = position.checked_sub(1).and_then(|i| state.posts.get(i)).map(link_to);
    let older = state.posts.get(position + 1).map(link_to);

    Ok(HtmlTemplate(PostTemplate {
        post: state.posts[position].clone(),
        newer,
        older,
        current_path: ActivePath::Home
    }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/blog/{slug}", get(post_handler))
}