---
title: Grouping URLs into multiple sitemaps
weight: 5
---

Splitting large sitemaps divides URLs across files purely by count. Sometimes you instead want to group URLs by meaning, for example one sitemap for your blog and another for the rest of the site. Grouping like this makes it easier to track indexing coverage per section in Google Search Console.

Pass a closure to `write_grouped_to_file`. It receives each `Url` and returns `Some(path)` for the file that URL belongs in. Every distinct path becomes its own sitemap file.

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let public = output.path();
# let fetcher = FakeFetcher::new()
#     .route("https://example.com/", FakeResponse::html("<a href='/blog/post'>Post</a>"))
#     .route("https://example.com/blog/post", FakeResponse::html("Post"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .write_grouped_to_file(|url| Some(if url.path().starts_with("/blog") {
        public.join("sitemap-blog.xml")
    } else {
        public.join("sitemap-pages.xml")
    })).await?;
# assert!(public.join("sitemap-blog.xml").exists());
# assert!(public.join("sitemap-pages.xml").exists());
# assert!(!public.join("sitemap.xml").exists());
# Ok(())
# }
```

Returning `None` (or an empty path) from the closure leaves that URL out of every sitemap, so the closure doubles as a filter.

## Writing a sitemap index

By default no sitemap index is written. Call `sitemap_index_path` to also generate an index that references each written sitemap. Set `public_directory` to the directory served by your site.

```rust
# use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let public = output.path();
# let fetcher = FakeFetcher::new()
#     .route("https://example.com/", FakeResponse::html("<a href='/blog/post'>Post</a>"))
#     .route("https://example.com/blog/post", FakeResponse::html("Post"));
SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .public_directory(public)
    .sitemap_index_path(public.join("sitemap.xml"))
    .write_grouped_to_file(|url| Some(if url.path().starts_with("/blog") {
        public.join("sitemap-blog.xml")
    } else {
        public.join("sitemap-pages.xml")
    })).await?;
# let xml = std::fs::read_to_string(public.join("sitemap.xml"))?;
# assert!(xml.contains("https://example.com/sitemap-blog.xml"));
# assert!(xml.contains("https://example.com/sitemap-pages.xml"));
# Ok(())
# }
```

## Combining with a maximum number of tags

When you combine grouping with `max_tags_per_sitemap`, a group that exceeds the limit is split further into numbered files (`sitemap-blog_0.xml`, `sitemap-blog_1.xml`, ...). Each of those chunks is listed in the index.

```rust
# use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let public = output.path();
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));
SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .max_tags_per_sitemap(20_000)
    .public_directory(public)
    .sitemap_index_path(public.join("sitemap.xml"))
    .write_grouped_to_file(|url| Some(if url.path().starts_with("/blog") {
        public.join("sitemap-blog.xml")
    } else {
        public.join("sitemap-pages.xml")
    })).await?;
# assert!(std::fs::read_to_string(public.join("sitemap.xml"))?.contains("sitemap-pages.xml"));
# Ok(())
# }
```
