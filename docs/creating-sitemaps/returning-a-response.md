---
title: Returning a response
weight: 7
---

- `Sitemap` and `SitemapIndex` implement Laravel's `http::IntoResponse`.
- Return an owned document directly from an async handler:

```rust
use laravel::Application;
use spatie_sitemap::{Sitemap, SitemapIndex};

async fn pages() -> laravel::Result<Sitemap> {
    let mut sitemap = Sitemap::new("https://example.com")?;
    sitemap.add("/page1").add("/page2");
    Ok(sitemap)
}

async fn index() -> laravel::Result<SitemapIndex> {
    let mut index = SitemapIndex::new("https://example.com")?;
    index.add("/sitemap.xml");
    Ok(index)
}

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# use laravel::testing::MakesHttpRequests;
# let root = tempfile::tempdir()?;
let app = Application::configure()
#   .for_testing(root.path())
    .with_routing(|routing, _| {
        routing.web(|route| {
            route.get("/sitemap.xml", pages);
            route.get("/sitemap_index.xml", index);
        });
    })
    .create();
# app.get("/sitemap.xml").await.assert_ok().assert_header("content-type", "text/xml").assert_see("https://example.com/page2");
# app.get("/sitemap_index.xml").await.assert_ok().assert_header("content-type", "text/xml");
# Ok(())
# }
```

Successful documents return status 200 and `text/xml` with the rendered XML bytes. Rendering errors become Laravel error responses rather than malformed XML with status 200. `to_response()` is also available when you need a fallible conversion before returning the document.
