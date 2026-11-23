---
title: Alternates
weight: 1
---

Multilingual sites may have several alternate versions of the same page (one per language). You can add alternates using the `add_alternate` method, which takes an alternate URL and the locale it belongs to.

```rust
use spatie_sitemap::{SitemapGenerator, tags::Url};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .get_sitemap().await?
    .add(Url::new("/extra-page")
        .add_alternate("/extra-pagina", "nl")
        .add_alternate("/page-supplementaire", "fr"))
    .write_to_file(&sitemap_path)?;
# assert!(std::fs::read_to_string(sitemap_path)?.contains("hreflang=\"nl\""));
# Ok(())
# }
```
