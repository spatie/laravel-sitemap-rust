---
title: Generating a sitemap
weight: 1
---

The easiest way is to crawl the given domain and generate a sitemap with all found links. The destination of the sitemap should be specified by `path`.

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new()
#     .route("https://example.com/", FakeResponse::html("<a href='/page'>Page</a>"))
#     .route("https://example.com/page", FakeResponse::html("Page"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .write_to_file(&path).await?;
# let xml = std::fs::read_to_string(path)?;
# assert!(xml.contains("<loc>https://example.com/page</loc>"));
# Ok(())
# }
```

The generated sitemap will look similar to this:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1" xmlns:video="http://www.google.com/schemas/sitemap-video/1.1" xmlns:news="http://www.google.com/schemas/sitemap-news/0.9">
    <url>
        <loc>https://example.com/</loc>
    </url>
    <url>
        <loc>https://example.com/page</loc>
    </url>
</urlset>
```

## Manually adding links

You can manually add links to a crawled sitemap:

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
    .add(Url::new("/extra-page"))
    .add(Url::new("/another-extra-page"))
    .write_to_file(&sitemap_path)?;
# let xml = std::fs::read_to_string(sitemap_path)?;
# assert!(xml.contains("https://example.com/extra-page"));
# assert!(xml.contains("https://example.com/another-extra-page"));
# Ok(())
# }
```
