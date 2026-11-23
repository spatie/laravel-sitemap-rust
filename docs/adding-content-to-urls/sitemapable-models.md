---
title: Sitemapable models
weight: 5
---

You can add your models directly by implementing the `Sitemapable` trait.

```rust
use spatie_sitemap::{Sitemapable, tags::Url};

struct Post { slug: String }

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Vec<Url> {
        vec![format!("/blog/{}", self.slug).into()]
    }
}
# assert_eq!(Post { slug: "hello".into() }.to_sitemap_tag()[0].url, "/blog/hello");
```

If you need more control, you can return a configured `Url` instead:

```rust
use chrono::{DateTime, Utc};
use spatie_sitemap::{Sitemapable, tags::Url};

struct Post { slug: String, updated_at: DateTime<Utc> }

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Vec<Url> {
        vec![Url::new(format!("/blog/{}", self.slug))
            .set_last_modification_date(self.updated_at)]
    }
}
# let post = Post { slug: "hello".into(), updated_at: Utc::now() };
# assert!(post.to_sitemap_tag()[0].last_modification_date.is_some());
```

Now you can add a single post model to the sitemap or even a whole collection.

```rust
use spatie_sitemap::Sitemap;
# use spatie_sitemap::{Sitemapable, tags::Url};
# struct Post { slug: String }
# impl Sitemapable for Post {
#     fn to_sitemap_tag(&self) -> Vec<Url> { vec![format!("/blog/{}", self.slug).into()] }
# }
# let posts = [Post { slug: "first-post".into() }, Post { slug: "second-post".into() }];
# let post = &posts[0];

Sitemap::new("https://example.com")?
    .add_sitemapable(post)
    .add_models(&posts);
# Ok::<(), spatie_sitemap::Error>(())
```

This way you can add all your pages without the need to crawl them.
