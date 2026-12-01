---
title: Manually creating a sitemap
weight: 2
---

- Create a `Sitemap` with the application's base URL.
- Add URL strings or configured entries, then render or write the document:

```rust
use chrono::DateTime;
use spatie_sitemap::{Sitemap, tags::Url};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

Sitemap::new("https://example.com")?
    .add("/page1")
    .add("/page2")
    .add(Url::new("/page3").set_last_modification_date(
        DateTime::parse_from_rfc3339("2016-01-01T00:00:00+00:00")?
    ))
    .write_to_file(&sitemap_path)?;
# let xml = std::fs::read_to_string(sitemap_path)?;
# assert_eq!(xml.matches("<url>").count(), 3);
# assert!(xml.contains("2016-01-01T00:00:00+00:00"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

You can check if the sitemap contains a specific URL and retrieve it:

```rust
# use spatie_sitemap::Sitemap;
# let mut sitemap = Sitemap::new("https://example.com")?;
# sitemap.add("/page2");
sitemap.has_url("/page2"); // returns true or false
sitemap.get_url("/page2"); // returns Some(&Url) or None
# assert!(sitemap.has_url("/page2"));
# assert_eq!(sitemap.get_url("/page2").unwrap().url, "/page2");
# Ok::<(), spatie_sitemap::Error>(())
```
