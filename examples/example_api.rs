use axum::Router;
use servedocs::{DocPage, ServedocsConfig, servedocs_router};

#[tokio::main]
async fn main() {
    // 1. Setup the documentation configuration
    let config = ServedocsConfig::new("ServedocsApi")
        .with_logo("https://api.dicebear.com/7.x/bottts/svg?seed=ServedocsApi") // Example logo
        .add_group(
            "Getting Started",
            vec![
                DocPage {
                    title: "Introduction",
                    slug: "intro",
                    emoji: Some("🚀"),
                    // content: "# Welcome to Servedocs\nThis is a Notion-style documentation crate.",
                    content: include_str!("INTRO.mdx"),
                },
                DocPage {
                    title: "Quick Start",
                    slug: "quickstart",
                    emoji: None, // Testing optional icons
                    // content: "## Step 1: Install\n`cargo add servedocs`",
                    content: include_str!("GETTING_STARTED.mdx"),
                },
            ],
        )
        .add_group(
            "Endpoints group example",
            vec![
                DocPage {
                    title: "User auth",
                    slug: "user-auth",
                    emoji: None,
                    content: "# User auth\nDetailed user authentication flow",
                },
                DocPage {
                    title: "Todo api",
                    slug: "todo-list",
                    emoji: None,
                    content: include_str!("TODO.mdx"),
                },
            ],
        );

    // 2. Build our main application router
    let app = Router::new().nest("/docs", servedocs_router(config)); // Mount the docs at /docs

    // 3. Run it
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("🚀 Documentation server running at http://127.0.0.1:3000/docs/intro");
    axum::serve(listener, app).await.unwrap();
}
