use std::{collections::HashSet, fs};
use chrono::NaiveDate;
use gray_matter::{Matter, ParsedEntity, engine::YAML};

use crate::{models::{blog_post::BlogPost, frontmatter::FrontMatter}, services::markdown::render_markdown};

fn reading_minutes(markdown: &str) -> u32 {
    const WORDS_PER_MINUTE: usize = 200;
    let words = markdown.split_whitespace().count();
    words.div_ceil(WORDS_PER_MINUTE).max(1) as u32
}

pub fn load_posts() -> Result<Vec<BlogPost>, Box<dyn std::error::Error>> {
    let matter = Matter::<YAML>::new();
    let mut posts = Vec::new();

    for entry in fs::read_dir("content/posts")? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
            continue;
        }
        let file = fs::read_to_string(&path)?;
        let parsed: ParsedEntity = matter.parse(&file)?;
        let frontmatter: FrontMatter = parsed
            .data
            .ok_or("Missing frontmatter")?
            .deserialize()?;
        let post = BlogPost {
            index: frontmatter.index,
            title: frontmatter.title,
            slug: frontmatter.slug,
            excerpt: frontmatter.excerpt,
            published_iso: NaiveDate::parse_from_str(&frontmatter.published, "%d %B %Y")
                .ok()
                .map(|date| date.format("%Y-%m-%d").to_string()),
            published: frontmatter.published,
            tags: frontmatter.tags,
            html: render_markdown(&parsed.content),
            reading_minutes: reading_minutes(&parsed.content),
        };

        posts.push(post);
    }

    let mut seen = HashSet::new();
    for post in &posts {
        if !seen.insert(&post.slug) {
            return Err(
                format!("Duplicate slug detected: {}", post.slug)
                    .into()
            );
        }
    }

    posts.sort_by(|a, b| {
        b.index.cmp(&a.index)
    });

    Ok(posts)
}