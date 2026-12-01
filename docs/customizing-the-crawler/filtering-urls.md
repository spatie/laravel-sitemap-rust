---
title: Filtering URLs
weight: 2
---

## Leaving out some links

- Return `None` from `has_crawled` to omit a fetched page from the sitemap.
- The crawler still discovers links on that page. Use `should_crawl` to prevent the request itself:

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new()
#     .route("https://example.com/", FakeResponse::html("<a href='/contact'>Contact</a>"))
#     .route("https://example.com/contact", FakeResponse::html("Contact"));
SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .has_crawled(|url, _response| {
        if url.segment(1) == Some("contact") {
            return None;
        }

        Some(url)
    })
    .write_to_file(&sitemap_path).await?;
# assert!(!std::fs::read_to_string(sitemap_path)?.contains("/contact"));
# Ok(())
# }
```

## Preventing the crawler from crawling some pages

You can also instruct the underlying crawler to not crawl some pages by passing a closure to `should_crawl`.

```rust
# use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new()
#     .route("https://example.com/", FakeResponse::html("<a href='/contact'>Contact</a>"))
#     .route("https://example.com/contact", FakeResponse::html("Contact"));
# let requests = fetcher.clone();
SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .should_crawl(|url: &url::Url| {
        // All pages will be crawled, except the contact page.
        // Links present on the contact page won't be added to the
        // sitemap unless they are present on a crawlable page.
        !url.path().contains("/contact")
    })
    .write_to_file(&sitemap_path).await?;
# assert!(!std::fs::read_to_string(sitemap_path)?.contains("/contact"));
# assert!(requests.requests().iter().all(|request| request.url.path() != "/contact"));
# Ok(())
# }
```
