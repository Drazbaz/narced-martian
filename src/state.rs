use std::sync::Arc;

use crate::models::blog_post::BlogPost;

#[derive(Debug, Clone)]
pub struct AppState {
    pub posts: Arc<Vec<BlogPost>>,
    pub site_url: Arc<str>,
}