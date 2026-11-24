---
title: Installation & setup
weight: 2
---

You can add the package as a path dependency:

```toml
[dependencies]
spatie-sitemap = { path = "../laravel-sitemap-rust" }
```

The package requires Rust 1.89 or newer.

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
use spatie_laravel_contracts::{Config, Runtime, resolve};
use spatie_laravel_standin::{Application, JsonConfig};
use spatie_sitemap::{Sitemap, SitemapServiceProvider};

let mut config = JsonConfig::default();
config.set("app.url", serde_json::json!("https://example.com"))?;
let app = Application::boot(config, &[&SitemapServiceProvider])?;
let sitemap = resolve::<Sitemap>(app.container())?;
# assert!(sitemap.get_tags().is_empty());
# Ok::<(), Box<dyn std::error::Error>>(())
```

See [PARITY.md](https://github.com/spatie/laravel-sitemap-rust/blob/main/PARITY.md) for runtime requirements and differences from the PHP API.
