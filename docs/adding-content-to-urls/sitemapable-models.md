---
title: Sitemapable models
weight: 5
---

- Implement `Sitemapable` on your application's model.
- Query the database normally and pass the models to `add_models`.
- Enable the database feature on your application's `laravel` dependency, such as `database-sqlite`:

```rust
use laravel::model::model;
use spatie_sitemap::{Sitemap, Sitemapable, tags::Url};

#[model]
pub struct Post {
    pub id: i64,
    pub slug: String,
    pub published: bool,
}

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Vec<Url> {
        vec![Url::new(format!("/blog/{}", self.slug))]
    }
}

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let root = tempfile::tempdir()?;
# let app = laravel::Application::configure().for_testing(root.path())
#   .with_env("DB_CONNECTION", "sqlite").with_env("DATABASE_URL", "sqlite::memory:").create();
# app.scope(async || {
# laravel::db::connection("sqlite")?.schema().create("posts", |table| {
#     table.id(); table.string("slug"); table.boolean("published");
# }).await?;
# let post = Post::create().slug("first-post").published(true).await?;
# Post::create().slug("draft").published(false).await?;
let posts = Post::query()
    .filter(Post::published.eq(true))
    .order_by(Post::id)
    .get().await?;

let mut sitemap = Sitemap::new("https://example.com")?;
sitemap.add_models(&posts);
# assert_eq!(sitemap.get_tags().len(), 1);
# assert!(sitemap.render()?.contains("https://example.com/blog/first-post"));
# sitemap.add_sitemapable(&post);
# assert_eq!(sitemap.get_tags().len(), 1);
# Ok::<_, laravel::Error>(())
# }).await
# }
```

`add_sitemapable(&post)` adds one model. `add_models(&posts)` accepts a queried collection. A model can return no URLs, one URL, or several URLs; duplicate URLs keep the first entry. Return a configured `Url` to add metadata such as a last modification date.

The package does not load models or decide which rows are public. Keep publication filters in your query, as above. This generates the sitemap without crawling your site.
