---
title: Returning a response
weight: 7
---

Both `Sitemap` and `SitemapIndex` implement `IntoResponse`, so you can convert them to a response in a route or controller:

```rust
use spatie_sitemap::{IntoResponse, Sitemap, SitemapIndex};

// In the sitemap.xml route:
# let response =
Sitemap::new("https://example.com")?
    .add("/page1")
    .add("/page2")
    .to_response()?;
# assert_eq!(response.headers["content-type"], "text/xml");
# assert!(String::from_utf8(response.body)?.contains("https://example.com/page2"));

// In the sitemap_index.xml route:
# let response =
SitemapIndex::new("https://example.com")?
    .add("/pages_sitemap.xml")
    .add("/posts_sitemap.xml")
    .to_response()?;
# assert_eq!(response.status, 200);
# assert!(String::from_utf8(response.body)?.contains("https://example.com/posts_sitemap.xml"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

This will return an XML response with the correct `text/xml` content type.
