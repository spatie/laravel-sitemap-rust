---
title: News
weight: 4
---

- Call `add_news` with the publication name, language, article title, and publication time.
- See [Google News Sitemaps](https://developers.google.com/search/docs/crawling-indexing/sitemaps/news-sitemap) for indexing requirements:

```rust
use chrono::Utc;
use spatie_sitemap::{Sitemap, tags::{News, Url}};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

Sitemap::new("https://example.com")?
    .add(Url::new("https://example.com/news-article")
        .add_news(News::new("Publication Name", "en", "Article title", Utc::now())))
    .write_to_file(&sitemap_path)?;
# assert!(std::fs::read_to_string(sitemap_path)?.contains("<news:title>Article title</news:title>"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

You can also pass optional parameters like `access` and `genres`:

```rust
use chrono::Utc;
use spatie_sitemap::{Sitemap, tags::{News, Url}};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

let options = [
    ("access".into(), News::OPTION_ACCESS_SUB.into()),
    ("genres".into(), format!("{}, {}", News::OPTION_GENRES_BLOG, News::OPTION_GENRES_OPINION)),
].into();

Sitemap::new("https://example.com")?
    .add(Url::new("https://example.com/news-article")
        .add_news(News::new("Publication Name", "en", "Article title", Utc::now())
            .set_options(options)))
    .write_to_file(&sitemap_path)?;
# assert!(std::fs::read_to_string(sitemap_path)?.contains("<news:access>Subscription</news:access>"));
# Ok::<(), Box<dyn std::error::Error>>(())
```
