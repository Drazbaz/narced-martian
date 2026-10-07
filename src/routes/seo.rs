use axum::{
    Router,
    extract::State,
    http::header,
    response::IntoResponse,
    routing::get,
};

use crate::state::AppState;

async fn robots_handler(State(state): State<AppState>) -> impl IntoResponse {
    let body = format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
        state.site_url
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body)
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

async fn sitemap_xml_handler(State(state): State<AppState>) -> impl IntoResponse {
    let site_url = &state.site_url;
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );

    let latest = state.posts.iter().filter_map(|p| p.published_iso.as_deref()).max();
    for path in ["/", "/about", "/sitemap"] {
        xml.push_str(&format!("  <url><loc>{}{}</loc>", xml_escape(site_url), path));
        if path == "/" && let Some(date) = latest {
            xml.push_str(&format!("<lastmod>{date}</lastmod>"));
        }
        xml.push_str("</url>\n");
    }

    for post in state.posts.iter() {
        xml.push_str(&format!(
            "  <url><loc>{}/blog/{}</loc>",
            xml_escape(site_url),
            xml_escape(&post.slug)
        ));
        if let Some(date) = &post.published_iso {
            xml.push_str(&format!("<lastmod>{date}</lastmod>"));
        }
        xml.push_str("</url>\n");
    }

    xml.push_str("</urlset>\n");
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], xml)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/robots.txt", get(robots_handler))
        .route("/sitemap.xml", get(sitemap_xml_handler))
}
