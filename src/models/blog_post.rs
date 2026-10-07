use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct BlogPost {
    pub index: u8,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub published: String,
    pub published_iso: Option<String>,
    pub tags: Vec<String>,
    pub html: String,
    pub reading_minutes: u32,
}