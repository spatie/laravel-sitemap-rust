---
title: Adding an XSL stylesheet
weight: 6
---

You can add an XSL stylesheet processing instruction to make your sitemaps human readable in browsers. Call `set_stylesheet` on either a `Sitemap` or `SitemapIndex`:

```rust
use spatie_sitemap::{Sitemap, SitemapIndex};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");
# let sitemap_index_path = output.path().join("sitemap-index.xml");

Sitemap::new("https://example.com")?
    .set_stylesheet("/sitemap.xsl")
    .add("/page1")
    .write_to_file(&sitemap_path)?;

SitemapIndex::new("https://example.com")?
    .set_stylesheet("/sitemap-index.xsl")
    .add("/pages_sitemap.xml")
    .write_to_file(&sitemap_index_path)?;
# assert!(std::fs::read_to_string(sitemap_path)?.contains("href=\"/sitemap.xsl\""));
# assert!(std::fs::read_to_string(sitemap_index_path)?.contains("href=\"/sitemap-index.xsl\""));
# Ok::<(), Box<dyn std::error::Error>>(())
```

When using `max_tags_per_sitemap` on a `Sitemap` with a stylesheet set, the stylesheet will be propagated to both the generated index and all chunk sitemaps.
