---
title: Creating a sitemap index
weight: 3
---

- Create an index with `SitemapIndex::new` and append sitemap URLs with `add`:

```rust
use spatie_sitemap::SitemapIndex;
# let output = tempfile::tempdir()?;
# let sitemap_index_path = output.path().join("sitemap.xml");

SitemapIndex::new("https://example.com")?
    .add("/pages_sitemap.xml")
    .add("/posts_sitemap.xml")
    .write_to_file(&sitemap_index_path)?;
# assert!(std::fs::read_to_string(sitemap_index_path)?.contains("https://example.com/posts_sitemap.xml"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

You can pass a `tags::Sitemap` object to manually set the `last_modification_date` property.

```rust
use chrono::{Duration, Utc};
use spatie_sitemap::{SitemapIndex, tags::Sitemap};
# let output = tempfile::tempdir()?;
# let sitemap_index_path = output.path().join("sitemap.xml");

SitemapIndex::new("https://example.com")?
    .add("/pages_sitemap.xml")
    .add(Sitemap::new("/posts_sitemap.xml")
        .set_last_modification_date(Utc::now() - Duration::days(1)))
    .write_to_file(&sitemap_index_path)?;
# assert!(std::fs::read_to_string(sitemap_index_path)?.contains("<lastmod>"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

You can check if the index contains a specific sitemap and retrieve it:

```rust
# use spatie_sitemap::SitemapIndex;
# let mut sitemap_index = SitemapIndex::new("https://example.com")?;
# sitemap_index.add("/pages_sitemap.xml");
sitemap_index.has_sitemap("/pages_sitemap.xml"); // returns true or false
sitemap_index.get_sitemap("/pages_sitemap.xml"); // returns Some(&Sitemap) or None
# assert!(sitemap_index.has_sitemap("/pages_sitemap.xml"));
# assert_eq!(sitemap_index.get_sitemap("/pages_sitemap.xml").unwrap().url, "/pages_sitemap.xml");
# Ok::<(), spatie_sitemap::Error>(())
```

The generated sitemap index will look similar to this:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
    <sitemap>
        <loc>https://example.com/pages_sitemap.xml</loc>
        <lastmod>2016-01-01T00:00:00+00:00</lastmod>
    </sitemap>
    <sitemap>
        <loc>https://example.com/posts_sitemap.xml</loc>
        <lastmod>2015-12-31T00:00:00+00:00</lastmod>
    </sitemap>
</sitemapindex>
```
