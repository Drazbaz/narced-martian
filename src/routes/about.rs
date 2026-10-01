use askama::Template;
use axum::{Router, extract::State, routing::get};

use crate::{routes::{ActivePath, HtmlTemplate}, state::AppState};

#[derive(Debug, Template)]
#[template(path="pages/about.html")]
pub struct AboutTemplate {
    pub current_path: ActivePath,
}

async fn about_handler(
    State(_state): State<AppState>,
) -> HtmlTemplate<AboutTemplate> {
    HtmlTemplate(AboutTemplate { current_path: ActivePath::About })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/about", get(about_handler))
}