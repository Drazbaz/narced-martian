use askama::Template;
use axum::{Router, extract::State, routing::get};

use crate::{routes::{ActivePath, HtmlTemplate, PageMeta}, state::AppState};

#[derive(Debug, Template)]
#[template(path="pages/about.html")]
pub struct AboutTemplate {
    pub current_path: ActivePath,
    pub meta: PageMeta,
}

async fn about_handler(
    State(state): State<AppState>,
) -> HtmlTemplate<AboutTemplate> {
    let meta = PageMeta::new(
        &state.site_url,
        "/about",
        "About",
        "A marine biologist turned software engineer who scuba dives, cycles and writes field notes. Why the Narced Martian is called that, and what to expect here.",
    );

    HtmlTemplate(AboutTemplate { current_path: ActivePath::About, meta })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/about", get(about_handler))
}