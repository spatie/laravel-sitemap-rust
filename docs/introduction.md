---
title: Introduction
weight: 1
---

This package can generate a sitemap without you having to add URLs to it manually. This works by crawling your entire site.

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

You can also create your sitemap manually:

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

Or you can have the best of both worlds by generating a sitemap and then adding more links to it:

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

You can also add your models directly by implementing the `Sitemapable` trait.

```rust
use spatie_sitemap::{Sitemapable, tags::Url};

struct Post { id: u64 }

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Vec<Url> {
        vec![format!("/blog/{}", self.id).into()]
    }
}
# assert_eq!(Post { id: 1 }.to_sitemap_tag()[0].url, "/blog/1");
```

Now you can add a single post model to the sitemap or even a whole collection.

```rust
use spatie_sitemap::Sitemap;
# use spatie_sitemap::{Sitemapable, tags::Url};
# struct Post { id: u64 }
# impl Sitemapable for Post {
#     fn to_sitemap_tag(&self) -> Vec<Url> { vec![format!("/blog/{}", self.id).into()] }
# }
# let posts = [Post { id: 1 }, Post { id: 2 }];
# let post = &posts[0];

Sitemap::new("https://example.com")?
    .add_sitemapable(post)
    .add_models(&posts);
# Ok::<(), spatie_sitemap::Error>(())
```

## We got badges

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=flat-square)](../LICENSE.md)
