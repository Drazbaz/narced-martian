# Narced Martian

> Field notes from beneath the sea and beyond the atmosphere.

A personal website and blog covering software development, systems testing, cycling, scuba diving, marine biology and personal projects. It's built with Rust, [Axum](https://github.com/tokio-rs/axum) and [Askama](https://github.com/askama-rs/askama).

## How it works

The site is intentionally simple and content-focused:

- **Markdown posts.** Each post is a Markdown file with YAML frontmatter, stored in the repository alongside the code.
- **Server-side rendering.** Axum serves the pages and Askama renders them from compile-time checked templates.
- **No CMS and no database.** Adding a post means adding a file.
- **No JavaScript required.** Every page can be read without it.

The goals are fast page loads, minimal dependencies and long-term maintainability.

## Getting started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable)

### Run locally

```sh
git clone <repo-url>
cd narced-martian
cargo run
```

Then open <http://localhost:3000>.

## Writing a post

Create a new Markdown file in `content/posts/`:

```markdown
---
title: "First night dive"
date: 2026-12-06
tags: [diving, marine-biology]
summary: "Surfacing under a sky full of stars."
---

Your post content goes here.
```

Restart the server and the post appears on the site.

## Project structure

```text
.
├── content/      # Markdown posts and pages
├── src/          # Rust source (routes, rendering, content loading)
├── static/       # CSS, images and other static assets
└── templates/    # Askama HTML templates
```

## Deployment

Push to git. That's it.

## Licence

- **Code:** [MIT](LICENSE)
- **Content** (posts, photos and other writing): © Narced Martian. All rights reserved.