use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct FrontMatter {
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub published: NaiveDate,
    pub tags: Vec<String>,
}