# Narced Martian

> Field notes from beneath the sea and beyond the atmosphere.

A personal website and blog built with Rust, Axum and Askama.

Narced Martian is a place for writing about software development, systems testing, cycling, scuba diving, marine biology and personal projects.

The name comes from **nitrogen narcosis**, the altered state divers can experience at depth. The Martian part is simply the result of looking beyond the ocean and continuing to explore.

---

## About

I hold a First-Class Honours degree in Marine Biology with Biodiversity and Conservation and currently work in software.

This website serves as my public corner of the internet for:

- Technical articles
- Development projects
- Cycling adventures
- Scuba diving logs
- Marine biology notes
- General field notes and observations

The site is intentionally simple and content-focused.

---

## Technology Stack

- Rust
- Axum
- Askama
- Markdown
- YAML Frontmatter
- CSS

No CMS.

No database.

Content is stored as Markdown files in the repository.

---

## Project Goals

- Fast page loads
- Minimal dependencies
- Server-side rendering
- Content stored alongside source code
- Simple deployment
- RSS support
- Long-term maintainability

---

## Content Structure

```text
content/
├── posts/
├── dives/
├── projects/
└── pages/
```

### Blog Post Example

```markdown
---
title: Building a Better Strava Client
slug: building-better-strava-client
published: 2026-09-03
summary: Why I started building UZAS.
tags:
  - rust
  - cycling
---

# Building a Better Strava Client

Content goes here.
```

---

## Repository Structure

```text
src/
├── main.rs
├── state.rs
│
├── routes/
│   ├── home.rs
│   ├── blog.rs
│   ├── pages.rs
│   └── projects.rs
│
├── models/
│   ├── blog_post.rs
│   ├── page.rs
│   └── dive.rs
│
├── services/
│   ├── content_loader.rs
│   ├── markdown.rs
│   └── rss.rs
│
└── templates/
    ├── index.rs
    ├── post.rs
    └── page.rs
```

---

## Running Locally

```bash
cargo run
```

The application starts an Axum web server and loads all content from disk during startup.

By default:

```text
http://localhost:3000
```

---

## Build

```bash
cargo build --release
```

---

## Planned Features

### Version 1

- Homepage
- Blog listing
- Blog posts
- About page
- Now page
- Sitemap
- SEO metadata

### Version 2

- Dive logs
- Project pages
- Strava integration
- Ride summaries

### Version 3

- Search
- Related articles
- Tags
- Reading time

---

## Philosophy

The website is intentionally Markdown-first.

Publishing a new article should be as simple as:

```text
Create markdown file
↓
Commit
↓
Push
↓
Deploy
```

Content should outlive frameworks.

---

## Licence

MIT