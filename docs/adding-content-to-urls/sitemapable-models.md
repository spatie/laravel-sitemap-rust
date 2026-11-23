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
use spatie_laravel_contracts::database::Query;
# use spatie_sitemap::{Sitemapable, tags::Url};
# use spatie_laravel_contracts::database::{Database, Model, Models, Table, Column, ColumnType};
# use spatie_laravel_standin::{adapters::LocalEvents, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct Post { id: Option<i64>, slug: String }
# impl Model for Post {
#     const TABLE: &'static str = "posts";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl Sitemapable for Post {
#     fn to_sitemap_tag(&self) -> Vec<Url> { vec![format!("/blog/{}", self.slug).into()] }
# }
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table {
#     name: "posts".into(),
#     columns: vec![Column { name: "slug".into(), kind: ColumnType::Text, nullable: false }],
#     unique: vec![],
# })?;
# let events = LocalEvents::default();
# let mut posts = Models::<Post>::new(&mut database, &events);
# let mut post = Post { id: None, slug: "first-post".into() };
# posts.save(&mut post)?;
# posts.save(&mut Post { id: None, slug: "second-post".into() })?;

Sitemap::new("https://example.com")?
    .add_sitemapable(&post)
    .add_models(&posts.query(&Query::default())?);
# Ok::<(), spatie_sitemap::Error>(())
```

This way you can add all your pages without the need to crawl them.
