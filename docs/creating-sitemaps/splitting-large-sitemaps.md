---
title: Splitting large sitemaps
weight: 4
---

When you have a large number of URLs, you can automatically split them into multiple sitemap files with a sitemap index. Call the `max_tags_per_sitemap` method to set the maximum number of URLs per file.

## When using the sitemap generator

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .max_tags_per_sitemap(20_000)
    .write_to_file(&sitemap_path).await?;
# assert!(std::fs::read_to_string(sitemap_path)?.contains("<sitemapindex"));
# assert!(output.path().join("sitemap_0.xml").exists());
# Ok(())
# }
```

## When building a sitemap manually

This also works when building a sitemap manually. When the number of URLs exceeds the limit, `write_to_file` and `write_to_disk` will automatically create chunk files (`sitemap_0.xml`, `sitemap_1.xml`, ...) and write a sitemap index as the main file:

```rust
use spatie_sitemap::Sitemap;
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

Sitemap::new("https://example.com")?
    .max_tags_per_sitemap(20_000)
    .add_all((0..20_001).map(|number| format!("/page-{number}")))
    .write_to_file(&sitemap_path)?;
# assert!(output.path().join("sitemap_0.xml").exists());
# assert!(output.path().join("sitemap_1.xml").exists());
# Ok::<(), Box<dyn std::error::Error>>(())
```

If the number of URLs is within the limit, a single sitemap file will be written as normal.

Splitting limits the number of entries per written file, not memory use or uncompressed XML bytes. The sitemap remains in memory. `get_sitemap` returns every accepted URL, and `render` and HTTP responses produce one URL set; only file and disk writes split the output. Writes are not transactional, and old chunk files are not deleted automatically.
