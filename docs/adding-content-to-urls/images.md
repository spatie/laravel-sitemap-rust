---
title: Images
weight: 2
---

- Call `add_image` with an image URL or a configured `Image` entry.
- See [Google Image Sitemaps](https://developers.google.com/search/docs/advanced/sitemaps/image-sitemaps) for indexing requirements:

```rust
use spatie_sitemap::{Sitemap, tags::{Image, Url}};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

Sitemap::new("https://example.com")?
    .add(Url::new("https://example.com")
        .add_image(Image::new("https://example.com/images/home.jpg")
            .set_caption("Home page image")))
    .write_to_file(&sitemap_path)?;
# assert!(std::fs::read_to_string(sitemap_path)?.contains("<image:caption>Home page image</image:caption>"));
# Ok::<(), Box<dyn std::error::Error>>(())
```
