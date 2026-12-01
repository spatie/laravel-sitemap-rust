---
title: Introduction
weight: 1
---

- Crawl a site to collect its successful pages automatically.
- Add URLs manually when crawling is unnecessary or incomplete.
- Use [installation and setup](installation-setup.md) to register the package with Laravel.

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .write_to_file(&path).await?;
# assert!(path.exists());
# Ok(())
# }
```

- To create a sitemap without a crawler, add URL strings or configured `Url` entries:

```rust
use chrono::{Duration, Utc};
use spatie_sitemap::{Sitemap, tags::Url};
# let output = tempfile::tempdir()?;
# let path = output.path().join("sitemap.xml");

Sitemap::new("https://example.com")?
    .add(Url::new("/home")
        .set_last_modification_date(Utc::now() - Duration::days(1)))
    .write_to_file(&path)?;
# assert!(std::fs::read_to_string(path)?.contains("https://example.com/home"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

- To add pages after crawling, call `get_sitemap` and edit the returned document:

```rust
use chrono::{Duration, Utc};
use spatie_sitemap::{SitemapGenerator, tags::Url};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .get_sitemap().await?
    .add(Url::new("/extra-page")
        .set_last_modification_date(Utc::now() - Duration::days(1)))
    .write_to_file(&path)?;
# assert!(std::fs::read_to_string(path)?.contains("https://example.com/extra-page"));
# Ok(())
# }
```

- To add models, implement `Sitemapable` and pass them to `add_models`:

```rust
use spatie_sitemap::{Sitemapable, tags::Url};

struct Post { slug: String }

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Vec<Url> {
        vec![format!("/blog/{}", self.slug).into()]
    }
}
# assert_eq!(Post { slug: "hello".into() }.to_sitemap_tag()[0].url, "/blog/hello");
```

- Use the same trait on Laravel `#[model]` types. See [Sitemapable models](adding-content-to-urls/sitemapable-models.md) for an executable SQLite example.
- Add [images](adding-content-to-urls/images.md), [videos](adding-content-to-urls/videos.md), [news](adding-content-to-urls/news.md), or [alternates](adding-content-to-urls/alternates.md) to entries.
- [Split large sitemaps](creating-sitemaps/splitting-large-sitemaps.md) or [group URLs](creating-sitemaps/grouping-urls-into-multiple-sitemaps.md) into separate files.
- [Handle errors](advanced-usage/handling-errors.md) with typed matches rather than message parsing.
