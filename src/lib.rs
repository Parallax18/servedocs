use axum::{
    Router,
    extract::{Path, State},
    response::{Html, IntoResponse},
    routing::get,
};
use std::sync::Arc;

use crate::html::render_html_template;
pub mod html;

/// Represents a single documentation page
#[derive(Clone, Debug)]
pub struct DocPage {
    pub title: &'static str,
    pub slug: &'static str,
    pub emoji: Option<&'static str>,
    pub content: &'static str,
}

/// Represents a group of pages in the sidebar
#[derive(Clone, Debug)]
pub struct DocGroup {
    pub name: &'static str,
    pub pages: Vec<DocPage>,
}

/// The main configuration for servedocs
#[derive(Clone, Debug)]
pub struct ServedocsConfig {
    pub api_name: String,
    pub groups: Vec<DocGroup>,
    pub logo_url: Option<String>,
}

impl ServedocsConfig {
    pub fn new(api_name: impl Into<String>) -> Self {
        Self {
            api_name: api_name.into(),
            groups: Vec::new(),
            logo_url: None,
        }
    }

    pub fn with_logo(mut self, url: impl Into<String>) -> Self {
        self.logo_url = Some(url.into());
        self
    }

    pub fn add_group(mut self, name: &'static str, pages: Vec<DocPage>) -> Self {
        self.groups.push(DocGroup { name, pages });
        self
    }
}

pub fn servedocs_router(config: ServedocsConfig) -> Router {
    let shared_config = Arc::new(config);

    Router::new()
        // Handle the root / path by redirecting to the first page
        .route("/", get(handle_index))
        // Dynamic route for all pages
        .route("/{page}", get(handle_page))
        .with_state(shared_config)
}

async fn handle_index(State(config): State<Arc<ServedocsConfig>>) -> impl IntoResponse {
    // Attempt to find the first slug available to redirect to
    let first_slug = config
        .groups
        .first()
        .and_then(|g| g.pages.first())
        .map(|p| p.slug.to_string())
        .unwrap_or_else(|| "404".to_string());

    handle_page(State(config), Path(first_slug)).await
}

async fn handle_page(
    State(config): State<Arc<ServedocsConfig>>,
    Path(page_slug): Path<String>,
) -> impl IntoResponse {
    // 1. Find the page data
    let page = config
        .groups
        .iter()
        .flat_map(|g| &g.pages)
        .find(|p| p.slug == page_slug);

    let content = page.map(|p| p.content).unwrap_or("# 404\nPage not found");

    // 2. Generate Sidebar HTML
    let mut sidebar_html = String::new();
    for group in &config.groups {
        sidebar_html.push_str(&format!("<div class='group-title'>{}</div>", group.name));
        for p in &group.pages {
            let active = if p.slug == page_slug { "active" } else { "" };

            // Handle optional emoji
            let emoji_html = match p.emoji {
                Some(e) => format!(r#"<span class="icon">{}</span>"#, e),
                None => "".to_string(),
            };

            sidebar_html.push_str(&format!(
                r#"<a href="./{}" class="nav-item {}">
                {}
                <span class="label">{}</span>
               </a>"#,
                p.slug, active, emoji_html, p.title
            ));
        }
    }

    // 3. Render the Template (We will define this function next)
    Html(render_html_template(&config, &sidebar_html, content))
}
