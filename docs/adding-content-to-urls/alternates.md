---
title: Alternates
weight: 1
---

- Call `add_alternate` for each translated version of a page.
- Pass the alternate URL and its language code:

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
