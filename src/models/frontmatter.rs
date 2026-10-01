use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct FrontMatter {
    pub index: u8,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub published: String,
    pub tags: Vec<String>,
}