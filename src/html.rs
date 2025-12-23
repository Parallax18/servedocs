use crate::ServedocsConfig;

pub fn render_html_template(config: &ServedocsConfig, sidebar_html: &str, content: &str) -> String {
    let logo_html = if let Some(ref url) = config.logo_url {
        format!(r#"<img src="{}" class="brand-logo" alt="logo">"#, url)
    } else {
        r#"<div class="default-logo"></div>"#.to_string()
    };

    format!(
        r#"
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{api_name} - Documentation</title>
  
  <link rel="preconnect" href="https://rsms.me/">
  <link rel="stylesheet" href="https://rsms.me/inter/inter.css">
  <link id="hljs-light" rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.8.0/styles/github.min.css">
  <link id="hljs-dark" rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.8.0/styles/github-dark.min.css" disabled>

  <style>
    :root {{
        --bg-main: #ffffff;
        --bg-sidebar: #fbfbfa;
        --bg-hover: rgba(55, 53, 47, 0.08);
        --bg-code: #f7f6f3;
        --text-main: #37352f;
        --text-secondary: rgba(25, 23, 17, 0.6);
        --border-color: rgba(0,0,0,0.05);
        --nav-width: 260px;
    }}

    [data-theme='dark'] {{
        --bg-main: #191919;
        --bg-sidebar: #202020;
        --bg-hover: rgba(255, 255, 255, 0.05);
        --bg-code: #252525;
        --text-main: #d4d4d4;
        --text-secondary: rgba(255, 255, 255, 0.45);
        --border-color: rgba(255, 255, 255, 0.05);
    }}

    body {{ 
        margin: 0; padding: 0;
        background: var(--bg-main); 
        color: var(--text-main);
        font-family: "Inter", -apple-system, sans-serif;
        display: flex;
        height: 100vh;
        overflow: hidden;
    }}

    /* Sidebar Area */
    nav {{
        width: var(--nav-width);
        background: var(--bg-sidebar);
        height: 100%;
        display: flex;
        flex-direction: column;
        border-right: 1px solid var(--border-color);
        padding: 12px 0;
        box-sizing: border-box;
    }}

    .brand {{
        font-weight: 600;
        padding: 8px 16px;
        margin-bottom: 12px;
        display: flex;
        align-items: center;
        gap: 10px;
        font-size: 14px;
    }}

    .brand-logo {{ width: 20px; height: 20px; object-fit: contain; border-radius: 4px; }}
    .default-logo {{ width: 20px; height: 20px; background: var(--text-main); border-radius: 4px; }}

    .sidebar-scroll {{ flex: 1; overflow-y: auto; padding: 0 12px; }}

    .group-title {{
        font-size: 11px;
        font-weight: 600;
        text-transform: uppercase;
        color: var(--text-secondary);
        padding: 16px 12px 4px 12px;
        letter-spacing: 0.05em;
    }}

    .nav-item {{
        display: flex;
        align-items: center;
        padding: 6px 12px;
        text-decoration: none;
        color: var(--text-main);
        font-size: 14px;
        border-radius: 4px;
        margin-bottom: 1px;
        transition: background 0.1s ease;
    }}

    .nav-item:hover, .nav-item.active {{ background: var(--bg-hover); }}
    .nav-item.active {{ font-weight: 500; }}
    
    .icon {{ margin-right: 8px; font-size: 16px; min-width: 20px; text-align: center; }}

    /* Content Area */
    main {{ flex: 1; overflow-y: auto; padding-top: 60px; scroll-behavior: smooth; }}
    .content-container {{ max-width: 800px; margin: 0 auto; padding: 0 40px 100px 40px; }}

    #content {{ line-height: 1.6; }}
    #content h1 {{ font-size: 40px; font-weight: 700; margin-bottom: 16px; }}
    #content h2 {{ font-size: 24px; border-bottom: 1px solid var(--border-color); padding-bottom: 4px; margin-top: 40px; }}
    
    pre {{
        background: var(--bg-code) !important;
        padding: 20px !important;
        border-radius: 8px;
        overflow-x: auto;
        margin: 1.5em 0;
    }}
    code {{ font-family: "SFMono-Regular", Menlo, monospace; font-size: 0.9em; }}

    /* Theme Toggle */
    .theme-toggle {{
        padding: 12px 16px;
        display: flex;
        align-items: center;
        gap: 8px;
        cursor: pointer;
        font-size: 13px;
        color: var(--text-secondary);
        border-top: 1px solid var(--border-color);
        user-select: none;
    }}
    .theme-toggle:hover {{ background: var(--bg-hover); color: var(--text-main); }}

    @media (max-width: 768px) {{
        nav {{ display: none; }}
        .content-container {{ padding: 20px; }}
    }}
  </style>
</head>
<body>
  <nav>
    <div class="brand">
        {logo_html}
        {api_name}
    </div>
    <div class="sidebar-scroll">
        {sidebar_html}
    </div>
    <div class="theme-toggle" onclick="toggleTheme()">
        <span id="theme-icon">🌙</span>
        <span id="theme-text">Dark Mode</span>
    </div>
  </nav>

  <main>
    <div class="content-container">
      <div id="content"></div>
    </div>
  </main>

  <script type="text/template" id="markdown-source">{content_raw}</script>

  <script src="https://cdn.jsdelivr.net/npm/marked/marked.min.js"></script>
  <script src="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.8.0/highlight.min.js"></script>
  
  <script>
    const markdown = document.getElementById('markdown-source').textContent;
    document.getElementById('content').innerHTML = marked.parse(markdown);
    hljs.highlightAll();

    function applyTheme(theme) {{
        document.documentElement.setAttribute('data-theme', theme);
        const isDark = theme === 'dark';
        document.getElementById('hljs-light').disabled = isDark;
        document.getElementById('hljs-dark').disabled = !isDark;
        document.getElementById('theme-icon').textContent = isDark ? '☀️' : '🌙';
        document.getElementById('theme-text').textContent = isDark ? 'Light' : 'Dark';
        localStorage.setItem('theme', theme);
    }}

    function toggleTheme() {{
        const current = document.documentElement.getAttribute('data-theme');
        applyTheme(current === 'dark' ? 'light' : 'dark');
    }}

    const savedTheme = localStorage.getItem('theme') || 
        (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
    applyTheme(savedTheme);
  </script>
</body>
</html>
        "#,
        api_name = config.api_name,
        logo_html = logo_html,
        sidebar_html = sidebar_html,
        content_raw = content
    )
}
