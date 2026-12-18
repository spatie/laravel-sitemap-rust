---
title: Installation & setup
weight: 2
---

Install version 0.1.4 from crates.io:

```toml
[dependencies]
spatie-laravel-sitemap = "0.1.4"
laravel = { package = "laravel-rust", version = ">=0.3.0, <1.0", default-features = false }
```

The package requires Rust 1.99 or newer. It uses `laravel-rust` >=0.3.0, <1.0, not a bundled runtime. Enable your application's framework features, such as `database-sqlite`, on its `laravel` dependency when needed.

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

To use application configuration, register `service_provider()` and set `app.url`:

```rust
use laravel::Application;
use spatie_sitemap::{Sitemap, SitemapConfig, service_provider};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let root = tempfile::tempdir()?;

let app = Application::configure()
#   .for_testing(root.path())
    .with_providers(|providers| { providers.add(service_provider()); })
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

The provider requires `spatie-laravel-package-tools` >=0.1.10, <1.0 and uses `SitemapConfig` as its package identity, so nested package providers remain distinct. The public return type remains `impl ServiceProvider`. Laravel 0.1 and 0.2 are no longer supported. No GitHub token is required to install the dependencies.

## Environment defaults

The provider reads these variables through Laravel's `Env`. Invalid booleans or numbers stop startup; application configuration can override valid values.

- `SITEMAP_EXECUTE_JAVASCRIPT`: `false` by default.
- `SITEMAP_CHROME_BINARY_PATH`: optional Chrome or Chromium executable path.
- `SITEMAP_REQUEST_TIMEOUT_SECONDS`: `10` by default.
- `SITEMAP_CONNECT_TIMEOUT_SECONDS`: `10` by default.
- `SITEMAP_ALLOW_PRIVATE_NETWORKS`: `false` by default. Enable only for trusted local or intranet sites.
- `SITEMAP_PUBLIC_DIRECTORY`: the application's public directory by default.

Direct calls to `SitemapGenerator::new` use `SitemapConfig::default()`, not application configuration. Use `from_config` or resolve the provider's generator to use application settings.

## Customization

- Implement `Sitemapable` on your application's own models. There is no package model or migration to replace.
- Use `crawl_profile` for a `CrawlPolicy` or closure, and `configure_crawler` for headers, authentication, redirects, proxies, cookies, TLS, or a custom transport.
- To share those choices throughout the application, override the transient `SitemapGenerator` binding in `with_services`. See [crawl profiles](customizing-the-crawler/crawl-profiles.md).
- Generation commands and queued jobs belong to the application. Register commands with Laravel's console and use Laravel jobs when queueing work; there are no package jobs or job options to override.
