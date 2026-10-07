use askama::Template;
use axum::{Router, extract::State, routing::get};

use crate::{routes::{ActivePath, HtmlTemplate, PageMeta}, state::AppState};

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
    pub meta: PageMeta,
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

    let meta = PageMeta::new(
        &state.site_url,
        "/sitemap",
        "Sitemap",
        "Every page and post on Narced Martian, in one place.",
    );

    HtmlTemplate(SitemapTemplate { posts, current_path: ActivePath::Sitemap, meta })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/sitemap", get(sitemap_handler))
}
