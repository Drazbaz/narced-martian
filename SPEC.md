# Narced Martian Developer Work Plan

A ticket-by-ticket implementation plan for building **Narced Martian** as a Markdown-first personal website using Rust, Axum, Askama and Tailwind CSS.

## Project Goal

Launch a fast, maintainable personal website with a working blog first. Add dive logs, cycling data, API integrations and other personal features only after the core site is deployed.

## Proposed Stack

- Rust
- Axum
- Askama
- CSS
- Markdown with YAML frontmatter
- File-based content loaded at application startup
- No database for the initial release

---

# Epic 1: Initial Project Setup

## NARC-1: Create the Repository

### Description

Create the Git repository and initial Rust project structure.

### Acceptance Criteria

- [ ] Rust project has been created.
- [ ] Git repository has been initialised.
- [ ] Appropriate `.gitignore` has been added.
- [ ] `README.md` describes the project and local setup.
- [ ] Initial commit has been completed.

### Dependencies

None.

---

## NARC-2: Configure Axum

### Description

Create the basic Axum application and HTTP server.

### Acceptance Criteria

- [ ] Application starts without errors.
- [ ] Server address and port are configurable.
- [ ] `GET /health` returns HTTP 200.
- [ ] Router is created separately from the server startup where practical.
- [ ] Shared application state can be supplied to handlers.
- [ ] Startup failures are returned as errors rather than handled with `unwrap()`.

### Dependencies

- NARC-1

---

## NARC-3: Configure Askama

### Description

Add Askama and render the first server-side HTML template.

### Acceptance Criteria

- [ ] Askama dependency has been added.
- [ ] `templates/layout.html` has been created.
- [ ] A basic homepage template extends the layout.
- [ ] `GET /` renders HTML successfully.
- [ ] Route handlers do not contain inline page markup.
- [ ] Template rendering errors return an appropriate server error response.

### Dependencies

- NARC-2

---

## NARC-4: Configure Tailwind CSS and Static Assets

### Description

Add the Tailwind build process and configure Axum to serve generated CSS, images and fonts.

### Acceptance Criteria

- [ ] Tailwind input stylesheet has been created.
- [ ] Tailwind scans Askama templates for class names.
- [ ] Generated CSS is written to the static assets directory.
- [ ] Axum serves files beneath `/static`.
- [ ] The base Askama layout loads the generated stylesheet.
- [ ] CSS changes can be rebuilt locally.
- [ ] Development and production build commands are documented.

### Dependencies

- NARC-3

---

# Epic 2: Content Engine

## NARC-5: Define the Blog Frontmatter Model

### Description

Define the YAML metadata required at the top of each Markdown blog post.

### Required Fields

- `title`
- `slug`
- `published`
- `summary`
- `tags`

### Acceptance Criteria

- [ ] `BlogFrontMatter` can be deserialised from YAML.
- [ ] Published dates use a strongly typed date where practical.
- [ ] Missing required fields produce a useful error.
- [ ] Invalid dates produce a useful error.
- [ ] Empty or invalid slugs are rejected.
- [ ] A representative example post has been added beneath `content/posts`.

### Dependencies

- NARC-1

---

## NARC-6: Implement the Markdown Content Loader

### Description

Read all blog post files from `content/posts` and convert them into application models.

### Acceptance Criteria

- [ ] All `.md` files in `content/posts` are discovered.
- [ ] Non-Markdown files are ignored.
- [ ] Each file is parsed into frontmatter and body content.
- [ ] File read errors identify the affected path.
- [ ] Frontmatter parse errors identify the affected path.
- [ ] Duplicate slugs cause application startup to fail with a clear error.
- [ ] Loader returns `Result<Vec<BlogPost>, ContentError>` or an equivalent explicit error type.

### Dependencies

- NARC-5

---

## NARC-7: Render Markdown as HTML

### Description

Convert the Markdown body of each post into HTML.

### Acceptance Criteria

- [ ] Headings render correctly.
- [ ] Paragraphs, links, lists and code blocks render correctly.
- [ ] Fenced code blocks are supported.
- [ ] Generated post HTML can be passed to Askama.
- [ ] The trust boundary around Askama's `safe` filter is documented.
- [ ] Raw HTML handling is deliberately enabled or disabled and covered by a test.

### Dependencies

- NARC-6

---

## NARC-8: Load and Cache Content at Startup

### Description

Load all posts once during application startup and store them in shared Axum state.

### Acceptance Criteria

- [ ] Posts are loaded before the server begins accepting requests.
- [ ] Invalid content prevents startup and reports a clear error.
- [ ] `AppState` exposes loaded posts to handlers.
- [ ] Request handlers do not read Markdown files from disk.
- [ ] Posts are sorted newest first.
- [ ] Application state is safely shareable between concurrent requests.

### Dependencies

- NARC-7

---

# Epic 3: Core Blog Features

## NARC-9: Build the Homepage Data Flow

### Description

Connect the homepage handler and Askama template to the content engine.

### Acceptance Criteria

- [ ] Homepage receives posts from `AppState`.
- [ ] A configurable number of recent posts is displayed.
- [ ] Posts are displayed newest first.
- [ ] Each post displays its title, publication date, summary and category or tags.
- [ ] Each post links to its detail route.
- [ ] The homepage still renders when no posts exist.

### Dependencies

- NARC-8

---

## NARC-10: Build the Blog Listing Page

### Description

Create the complete blog archive at `/blog`.

### Acceptance Criteria

- [ ] `GET /blog` returns HTTP 200.
- [ ] All published posts are listed.
- [ ] Posts are ordered newest first.
- [ ] Title, date, summary and tags are visible.
- [ ] Every post links to `/blog/{slug}`.
- [ ] Empty-state content is displayed when no posts exist.

### Dependencies

- NARC-8

---

## NARC-11: Build the Blog Detail Page

### Description

Render an individual post using its slug.

### Acceptance Criteria

- [ ] `GET /blog/{slug}` finds the correct post.
- [ ] Frontmatter title and publication date are displayed.
- [ ] Rendered Markdown body is displayed.
- [ ] Tags are displayed where present.
- [ ] Unknown slugs return a custom HTTP 404 page.
- [ ] Handler contains no `unwrap()` calls that could panic on user input.

### Dependencies

- NARC-8

---

## NARC-12: Add the About Page

### Description

Create an About page that explains the Narced Martian name and personal background.

### Acceptance Criteria

- [ ] `GET /about` returns HTTP 200.
- [ ] Page content is sourced from Markdown.
- [ ] Page explains the nitrogen narcosis reference.
- [ ] Page includes the Marine Biology with Biodiversity and Conservation background.
- [ ] Page uses the standard site layout.

### Dependencies

- NARC-7

---

## NARC-13: Add the Now Page

### Description

Create a Markdown-driven page describing current projects, interests and activities.

### Acceptance Criteria

- [ ] `GET /now` returns HTTP 200.
- [ ] Content is sourced from `content/pages/now.md`.
- [ ] Page includes a visible last-updated date.
- [ ] Page uses the standard site layout.

### Dependencies

- NARC-7

---

# Epic 4: Narced Martian Design

## NARC-14: Implement the Homepage Design

### Description

Convert the approved Narced Martian homepage mock-up into Askama and Tailwind markup.

### Acceptance Criteria

- [ ] Hero section includes the Narced Martian identity.
- [ ] “Diver · Marine biologist · Developer” is displayed.
- [ ] Origin story section explains the name.
- [ ] Recent writing is populated from loaded posts.
- [ ] Current project section is present.
- [ ] Navigation links to the implemented pages.
- [ ] Layout does not require client-side JavaScript for core functionality.

### Dependencies

- NARC-4
- NARC-9
- NARC-12

---

## NARC-15: Integrate the Martian Avatar

### Description

Add the generated Martian diver portrait to the homepage and appropriate metadata.

### Acceptance Criteria

- [ ] Optimised WebP or AVIF image is used, with a suitable fallback if required.
- [ ] Image dimensions are specified to reduce layout shift.
- [ ] Alternative text is meaningful.
- [ ] Image remains sharp on high-density displays.
- [ ] Image is responsive on mobile and desktop.

### Dependencies

- NARC-14

---

## NARC-16: Integrate the Logo and Favicon

### Description

Add the transparent Narced Martian wordmark and browser icons.

### Acceptance Criteria

- [ ] Wordmark is displayed in the intended navigation or hero location.
- [ ] Logo has a transparent background.
- [ ] Favicon is configured.
- [ ] Apple touch icon is configured.
- [ ] Logo remains legible at supported screen sizes.

### Dependencies

- NARC-14

---

## NARC-17: Complete Responsive and Accessible Styling

### Description

Ensure the site works across mobile, tablet and desktop layouts and meets basic accessibility expectations.

### Acceptance Criteria

- [ ] Navigation works using a keyboard.
- [ ] Focus states are visible.
- [ ] Heading levels follow a logical order.
- [ ] Colour contrast is checked.
- [ ] Layout has been tested at representative mobile, tablet and desktop widths.
- [ ] Content remains usable without JavaScript.
- [ ] Reduced-motion preferences are respected where animation is used.

### Dependencies

- NARC-15
- NARC-16

---

# Epic 5: Publishing and Discoverability

## NARC-18: Generate an RSS Feed

### Description

Expose recent blog posts through `/rss.xml`.

### Acceptance Criteria

- [ ] `GET /rss.xml` returns valid XML.
- [ ] Feed contains recent published posts.
- [ ] Each item includes title, canonical link, publication date and summary.
- [ ] Feed includes the site title and description.
- [ ] Feed URL is linked from the HTML `<head>`.

### Dependencies

- NARC-10
- NARC-11

---

## NARC-19: Generate a Sitemap

### Description

Create `/sitemap.xml` for public pages and blog posts.

### Acceptance Criteria

- [ ] Homepage is included.
- [ ] Blog archive is included.
- [ ] Every published post is included.
- [ ] About and Now pages are included.
- [ ] URLs use the configured production base URL.

### Dependencies

- NARC-10
- NARC-11
- NARC-12
- NARC-13

---

## NARC-20: Add SEO and Social Metadata

### Description

Add reusable page metadata to the base Askama layout.

### Acceptance Criteria

- [ ] Every page has a unique `<title>`.
- [ ] Every page has a meta description.
- [ ] Canonical URLs are present.
- [ ] Open Graph title, description, URL and image are present.
- [ ] Article pages include appropriate article metadata.
- [ ] Default social image is configured.

### Dependencies

- NARC-15
- NARC-16
- NARC-19

---

# Epic 6: Deployment

## NARC-21: Containerise the Application

### Description

Create a reproducible production image for the Axum application.

### Acceptance Criteria

- [ ] Multi-stage container build compiles the Rust binary.
- [ ] Runtime image contains only required runtime files.
- [ ] Templates, content and static assets are included.
- [ ] Application runs as a non-root user where practical.
- [ ] Container exposes the configured HTTP port.
- [ ] Health check succeeds inside the container.

### Dependencies

- NARC-17

---

## NARC-22: Deploy the Initial Site

### Description

Deploy the containerised application to the selected hosting provider.

### Acceptance Criteria

- [ ] Site is publicly accessible through the production domain.
- [ ] HTTPS is enabled.
- [ ] HTTP redirects to HTTPS.
- [ ] `/health` can be used by the hosting platform.
- [ ] Application logs are accessible.
- [ ] Required environment variables are documented.

### Dependencies

- NARC-21

---

## NARC-23: Add Continuous Deployment

### Description

Automatically build and deploy the site after changes are merged or pushed to the production branch.

### Acceptance Criteria

- [ ] CI runs Rust formatting checks.
- [ ] CI runs Clippy.
- [ ] CI runs automated tests.
- [ ] Tailwind production CSS is generated.
- [ ] Container image is built successfully.
- [ ] Successful production-branch builds deploy the site.
- [ ] Failed checks prevent deployment.
- [ ] Deployment secrets are not committed to the repository.

### Dependencies

- NARC-22

---

# Epic 7: Personal Content Features

These tickets should begin only after the core blog is live.

## NARC-24: Add Dive Log Content

### Description

Add a structured Markdown content type for scuba-diving logs.

### Suggested Frontmatter

- `title`
- `slug`
- `date`
- `location`
- `max_depth_metres`
- `bottom_time_minutes`
- `visibility_metres`
- `species`

### Acceptance Criteria

- [ ] Dive logs are loaded from `content/dives`.
- [ ] `/dives` lists all dive logs.
- [ ] `/dives/{slug}` displays an individual dive.
- [ ] Invalid dive metadata produces a useful startup error.
- [ ] Units are displayed consistently.

### Dependencies

- NARC-23

---

## NARC-25: Add Project Content

### Description

Add Markdown-driven project pages, beginning with UZAS.

### Acceptance Criteria

- [ ] Projects are loaded from `content/projects`.
- [ ] `/projects` lists available projects.
- [ ] `/projects/{slug}` displays a project page.
- [ ] Homepage can feature a selected project.
- [ ] UZAS has an initial project page.

### Dependencies

- NARC-23

---

## NARC-26: Create an External API Service Boundary

### Description

Introduce a consistent internal structure for future external API integrations without coupling request handlers directly to third-party clients.

### Acceptance Criteria

- [ ] API clients live beneath `services` or an equivalent module.
- [ ] Route handlers depend on an application-level service interface or state object.
- [ ] HTTP timeouts are configured.
- [ ] Third-party errors are converted into application errors.
- [ ] Secrets are read from environment variables.
- [ ] External API failures do not crash the application.

### Dependencies

- NARC-23

---

## NARC-27: Add Strava Integration

### Description

Display selected cycling information from Strava through the external API service boundary.

### Acceptance Criteria

- [ ] Strava credentials are supplied securely.
- [ ] Access token refresh is handled explicitly.
- [ ] HTTP failures return typed errors.
- [ ] Retrieved data is cached so page requests do not always call Strava directly.
- [ ] Homepage can display the latest selected ride data.
- [ ] Site remains usable when Strava is unavailable.
- [ ] Private activity details are not exposed unintentionally.

### Dependencies

- NARC-26

---

# Epic 8: Optional Enhancements

Do not begin these tickets before the first production release unless one is required for launch.

## NARC-28: Add Tag Pages

### Acceptance Criteria

- [ ] Tags link to `/tags/{tag}`.
- [ ] Tag pages list matching posts.
- [ ] Tag matching is case-normalised.
- [ ] Unknown tags return HTTP 404.

### Dependencies

- NARC-10

---

## NARC-29: Add Reading Time

### Acceptance Criteria

- [ ] Reading time is calculated from article text.
- [ ] Reading time is displayed consistently on listing and detail pages.
- [ ] Calculation is covered by a unit test.

### Dependencies

- NARC-11

---

## NARC-30: Add Related Articles

### Acceptance Criteria

- [ ] Related posts are selected using explicit criteria such as shared tags.
- [ ] Current post is excluded.
- [ ] Duplicate recommendations are excluded.
- [ ] Section is hidden when no related posts exist.

### Dependencies

- NARC-28

---

## NARC-31: Add Site Search

### Acceptance Criteria

- [ ] Visitors can search post titles and summaries.
- [ ] Search remains usable with JavaScript disabled, or the JavaScript requirement is deliberately documented.
- [ ] Empty and no-result states are handled.
- [ ] Search input has an accessible label.

### Dependencies

- NARC-10

---

# Recommended Delivery Order

## Milestone 1: Working Skeleton

1. NARC-1: Create the Repository
2. NARC-2: Configure Axum
3. NARC-3: Configure Askama
4. NARC-4: Configure Tailwind CSS and Static Assets

## Milestone 2: Markdown Blog Engine

5. NARC-5: Define the Blog Frontmatter Model
6. NARC-6: Implement the Markdown Content Loader
7. NARC-7: Render Markdown as HTML
8. NARC-8: Load and Cache Content at Startup

## Milestone 3: Usable Blog

9. NARC-9: Build the Homepage Data Flow
10. NARC-10: Build the Blog Listing Page
11. NARC-11: Build the Blog Detail Page
12. NARC-12: Add the About Page
13. NARC-13: Add the Now Page

## Milestone 4: Branded Website

14. NARC-14: Implement the Homepage Design
15. NARC-15: Integrate the Martian Avatar
16. NARC-16: Integrate the Logo and Favicon
17. NARC-17: Complete Responsive and Accessible Styling

## Milestone 5: Production Release

18. NARC-18: Generate an RSS Feed
19. NARC-19: Generate a Sitemap
20. NARC-20: Add SEO and Social Metadata
21. NARC-21: Containerise the Application
22. NARC-22: Deploy the Initial Site
23. NARC-23: Add Continuous Deployment

## Milestone 6: Personal Platform Features

24. NARC-24: Add Dive Log Content
25. NARC-25: Add Project Content
26. NARC-26: Create an External API Service Boundary
27. NARC-27: Add Strava Integration

## Milestone 7: Optional Improvements

28. NARC-28: Add Tag Pages
29. NARC-29: Add Reading Time
30. NARC-30: Add Related Articles
31. NARC-31: Add Site Search

---

# Definition of Done

A ticket is complete when:

- [ ] Acceptance criteria are satisfied.
- [ ] New behaviour has appropriate automated tests.
- [ ] Rust code passes `cargo fmt`.
- [ ] Rust code passes `cargo clippy` without unexplained warnings.
- [ ] Error paths are handled without avoidable `unwrap()` or `expect()` calls.
- [ ] Documentation is updated where behaviour or setup has changed.
- [ ] The feature has been manually checked at representative screen sizes if it affects the UI.
- [ ] No credentials, tokens or private content have been committed.

# Initial Release Boundary

The first production release should include tickets **NARC-1 through NARC-23**. Dive logs, projects and API integrations should follow after the blog is working and publicly deployed.
