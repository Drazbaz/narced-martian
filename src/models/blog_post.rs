use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct BlogPost {
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub published: NaiveDate,
    pub tags: Vec<String>,
    pub html: String,
}