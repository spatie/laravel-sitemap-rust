---
title: Installation & setup
weight: 2
---

You can add the package as a path dependency:

```toml
[dependencies]
spatie-sitemap = { path = "../laravel-sitemap-rust" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

The package requires Rust 1.99 or newer. It uses the published `laravel-rust` 0.1.0 crates, not a bundled runtime. Enable your application's framework features, such as `database-sqlite`, on its `laravel` dependency when needed.

## Configuring the package

You can configure the sitemap generator with `SitemapConfig`:

```rust
use spatie_sitemap::{SitemapConfig, SitemapGenerator};

let generator = SitemapGenerator::new("https://example.com")?
    .with_config(SitemapConfig {
        execute_javascript: false,
        chrome_binary_path: None,
        request_timeout_seconds: 10,
        connect_timeout_seconds: 10,
        allow_private_networks: false,
        public_directory: "public".into(),
    });
# let _ = generator;
# Ok::<(), spatie_sitemap::Error>(())
```

To use application configuration, register `SitemapServiceProvider` and set `app.url`:

```rust
use laravel::Application;
use spatie_sitemap::{Sitemap, SitemapConfig, SitemapServiceProvider};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let root = tempfile::tempdir()?;

let app = Application::configure()
#   .for_testing(root.path())
    .with_providers(|providers| { providers.add(SitemapServiceProvider); })
    .with_config(|config, _| {
        config.app.url = "https://example.com".into();
        config.section_mut::<SitemapConfig>().request_timeout_seconds = 7;
    })
    .create();
app.boot().await?;
let sitemap = app.resolve::<Sitemap>().await;
# assert!(sitemap.get_tags().is_empty());
# Ok(())
# }
```

The provider registers typed configuration and fresh `Sitemap`, `SitemapIndex`, and `SitemapGenerator` services. `public_directory` defaults to the application's public path. Application configuration runs after the defaults. Use `SitemapGenerator::from_config(app.config(), crawl_url)` when crawling a URL other than `app.url`. A generator is consumed by a crawl, so create one for each run. Database models and storage use the application's normal framework configuration.
