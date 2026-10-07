use askama::Template;
use axum::{Router, extract::{Path, State}, http::StatusCode, routing::get};

use crate::{models::blog_post::BlogPost, routes::{ActivePath, HtmlTemplate, PageMeta}, state::AppState};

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
    current_path: ActivePath,
    meta: PageMeta,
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

    let post = state.posts[position].clone();
    let path = format!("/blog/{}", post.slug);
    let mut meta = PageMeta::new(&state.site_url, &path, post.title.clone(), post.excerpt.clone());
    meta.og_type = "article";
    meta.published_iso = post.published_iso.clone();
    let json_ld = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "BlogPosting",
        "headline": post.title,
        "description": post.excerpt,
        "url": meta.canonical_url,
        "image": meta.image_url,
        "datePublished": post.published_iso,
        "keywords": post.tags,
        "author": { "@type": "Person", "name": "The Narced Martian" },
    });
    let meta = meta.with_json_ld(json_ld);

    Ok(HtmlTemplate(PostTemplate {
        post,
        newer,
        older,
        current_path: ActivePath::Home,
        meta,
    }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/blog/{slug}", get(post_handler))
}