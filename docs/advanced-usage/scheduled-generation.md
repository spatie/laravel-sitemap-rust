---
title: Scheduled generation
weight: 1
---

Your site will probably be updated from time to time. In order to let your sitemap reflect these changes, you can run the generator periodically.

You could set up a `sitemap-generate` executable much like this one:

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
#   let output = tempfile::tempdir()?;
#   let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));
    let sitemap_path = std::path::Path::new("public/sitemap.xml");
#   let sitemap_path = output.path().join(sitemap_path.file_name().unwrap());
    SitemapGenerator::new("https://example.com")?
#       .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
        .write_to_file(&sitemap_path).await?;

    Ok(())
}
```

That executable can then be scheduled daily with cron:

```cron
0 0 * * * /path/to/sitemap-generate
```
