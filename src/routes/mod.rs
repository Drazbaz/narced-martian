use askama::Template;
use axum::{Router, http::StatusCode, response::{Html, IntoResponse, Response}};

use crate::state::AppState;

pub mod about;
pub mod blog;
pub mod index;
pub mod healthcheck;
pub mod sitemap;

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
}