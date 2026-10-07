use askama::Template;
use axum::{Router, extract::State, routing::get};

use crate::{routes::{ActivePath, HtmlTemplate}, state::AppState};

#[derive(Debug)]
pub struct SitemapPost {
    pub title: String,
    pub slug: String,
    pub published: String,
}

#[derive(Debug, Template)]
#[template(path="pages/sitemap.html")]
pub struct SitemapTemplate {
    pub posts: Vec<SitemapPost>,
    pub current_path: ActivePath,
}

async fn sitemap_handler(
    State(state): State<AppState>,
) -> HtmlTemplate<SitemapTemplate> {
    let posts = state
        .posts
        .iter()
        .map(|p| SitemapPost {
            title: p.title.clone(),
            slug: p.slug.clone(),
            published: p.published.clone(),
        })
        .collect();

    HtmlTemplate(SitemapTemplate { posts, current_path: ActivePath::Sitemap })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/sitemap", get(sitemap_handler))
}
