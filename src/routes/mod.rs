use askama::Template;
use axum::{Router, http::StatusCode, response::{Html, IntoResponse, Response}};

use crate::state::AppState;

pub mod about;
pub mod blog;
pub mod index;
pub mod healthcheck;
pub mod seo;
pub mod sitemap;

/// Head metadata shared by every page; URLs are absolute so they work for canonical and social tags.
#[derive(Debug)]
pub struct PageMeta {
    pub title: String,
    pub description: String,
    pub canonical_url: String,
    pub image_url: String,
    pub og_type: &'static str,
    pub published_iso: Option<String>,
    pub json_ld: Option<String>,
}

impl PageMeta {
    pub fn new(
        site_url: &str,
        path: &str,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            canonical_url: format!("{site_url}{path}"),
            image_url: format!("{site_url}/static/images/hero.webp"),
            og_type: "website",
            published_iso: None,
            json_ld: None,
        }
    }

    pub fn with_json_ld(mut self, value: serde_json::Value) -> Self {
        // Keeps the JSON from closing the surrounding <script> element.
        self.json_ld = Some(value.to_string().replace("</", "<\\/"));
        self
    }
}

pub struct HtmlTemplate<T>(pub T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum ActivePath {
    Home,
    About,
    Sitemap,
}

pub fn router() -> Router<AppState> {
    Router::new()
    .merge(index::router())
    .merge(healthcheck::router())
    .merge(blog::router())
    .merge(about::router())
    .merge(sitemap::router())
    .merge(seo::router())
}