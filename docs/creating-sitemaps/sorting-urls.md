---
title: Sorting URLs
weight: 8
---

- Call `sort()` to order entries lexicographically by URL.
- Sorting is case-sensitive and does not resolve relative URLs first:

```rust
use spatie_sitemap::Sitemap;

let mut sitemap = Sitemap::new("https://example.com")?;
sitemap
    .add("/zoo")
    .add("/blog")
    .add("/about")
    .add("/contact")
    .sort();
# assert_eq!(sitemap.get_tags()[0].url, "/about");
# assert_eq!(sitemap.get_tags()[3].url, "/zoo");
# Ok::<(), spatie_sitemap::Error>(())
```

The `sort()` method will arrange all URLs in alphabetical order.

## Case Sensitivity

The sort operation is case-sensitive, with uppercase letters sorted before lowercase letters. For example:

```rust
# use spatie_sitemap::Sitemap;
let mut sitemap = Sitemap::new("https://example.com")?;
sitemap
    .add("/Zebra")
    .add("/apple")
    .add("/BANANA")
    .sort();

// Results in order: /BANANA, /Zebra, /apple
# assert_eq!(sitemap.get_tags().iter().map(|tag| tag.url.as_str()).collect::<Vec<_>>(),
#     ["/BANANA", "/Zebra", "/apple"]);
# Ok::<(), spatie_sitemap::Error>(())
```

## Method Chaining

The `sort()` method returns the sitemap instance, allowing you to chain it with other methods:

```rust
# use spatie_sitemap::Sitemap;
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");
Sitemap::new("https://example.com")?
    .add("/page1")
    .add("/page3")
    .add("/page2")
    .sort()
    .write_to_file(&sitemap_path)?;
# let xml = std::fs::read_to_string(sitemap_path)?;
# assert!(xml.find("/page2").unwrap() < xml.find("/page3").unwrap());
# Ok::<(), Box<dyn std::error::Error>>(())
```
