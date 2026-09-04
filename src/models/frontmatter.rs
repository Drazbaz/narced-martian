use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct FrontMatter {
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub published: NaiveDate,
    pub tags: Vec<String>,
}