---
title: Returning a response
weight: 7
---

Both `Sitemap` and `SitemapIndex` implement `IntoResponse`, so you can convert them to a response in a route or controller:

```rust
use spatie_sitemap::{IntoResponse, Response, Sitemap, SitemapIndex};

fn sitemap() -> spatie_sitemap::Result<Response> {
    Sitemap::new("https://example.com")?
        .add("/page1")
        .add("/page2")
        .to_response()
}

fn sitemap_index() -> spatie_sitemap::Result<Response> {
    SitemapIndex::new("https://example.com")?
        .add("/pages_sitemap.xml")
        .add("/posts_sitemap.xml")
        .to_response()
}
# assert_eq!(sitemap()?.headers["content-type"], "text/xml");
# assert_eq!(sitemap_index()?.status, 200);
# Ok::<(), spatie_sitemap::Error>(())
```

This will return an XML response with the correct `text/xml` content type.
