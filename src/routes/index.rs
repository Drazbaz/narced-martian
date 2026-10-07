use askama::Template;
use axum::{Router, extract::State, routing::get};

use crate::{models::blog_post::BlogPost, routes::{ActivePath, HtmlTemplate, PageMeta}, state::AppState};

#[derive(Debug, Template)]
#[template(path="pages/index.html")]
pub struct IndexTemplate {
    pub posts: Vec<BlogPost>,
    pub current_path: ActivePath,
    pub meta: PageMeta,
}

async fn index_handler(
    State(state): State<AppState>,
) -> HtmlTemplate<IndexTemplate> {
    let meta = PageMeta::new(
        &state.site_url,
        "/",
        "Home",
        "Field notes from a marine biologist, scuba diver and software developer. Thoughts on software engineering, cars, cycling, conservation and life beneath the surface.",
    )
    .with_json_ld(serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": "Narced Martian",
        "url": state.site_url.as_ref(),
        "description": "Field notes from beneath the sea and beyond the atmosphere.",
    }));

    HtmlTemplate(IndexTemplate {
        posts: state.posts.to_vec(),
        current_path: ActivePath::Home,
        meta,
    })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index_handler))
}