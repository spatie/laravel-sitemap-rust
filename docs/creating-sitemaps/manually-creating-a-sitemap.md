---
title: Manually creating a sitemap
weight: 2
---

You can create a sitemap entirely by hand, without crawling:

```rust
use chrono::DateTime;
use spatie_sitemap::{Sitemap, tags::Url};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

let mut sitemap = Sitemap::new("https://example.com")?;
sitemap
    .add("/page1")
    .add("/page2")
    .add(Url::new("/page3").set_last_modification_date(
        DateTime::parse_from_rfc3339("2016-01-01T00:00:00+00:00")?
    ))
    .write_to_file(&sitemap_path)?;
# assert_eq!(sitemap.get_tags().len(), 3);
# assert!(std::fs::read_to_string(sitemap_path)?.contains("2016-01-01T00:00:00+00:00"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

You can check if the sitemap contains a specific URL and retrieve it:

```rust
# use spatie_sitemap::Sitemap;
# let mut sitemap = Sitemap::new("https://example.com")?;
# sitemap.add("/page2");
assert!(sitemap.has_url("/page2"));
let url = sitemap.get_url("/page2"); // Some(&Url) or None
# assert_eq!(url.unwrap().url, "/page2");
# Ok::<(), spatie_sitemap::Error>(())
```
