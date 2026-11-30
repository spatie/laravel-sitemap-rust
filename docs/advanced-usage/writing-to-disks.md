---
title: Writing to disks
weight: 2
---

Pass a real `laravel::storage::Disk` to `write_to_disk` and await the write inside the application's context:

```rust
use laravel::storage;
use spatie_sitemap::{Sitemap, SitemapIndex};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let root = tempfile::tempdir()?;
# let app = laravel::Application::configure().for_testing(root.path()).create();
# app.scope(async || {

let disk = storage::disk("public")?;
Sitemap::new("https://example.com")?
    .add("/page")
    .write_to_disk(&disk, "maps/pages.xml").await?;

SitemapIndex::new("https://example.com")?
    .add("/storage/maps/pages.xml")
    .write_to_disk(&disk, "sitemap.xml").await?;
# assert!(disk.get("maps/pages.xml").await?.starts_with(b"<?xml"));
# assert!(disk.get("sitemap.xml").await?.starts_with(b"<?xml"));
# Ok::<_, laravel::Error>(())
# }).await
# }
```

Laravel's default `public` disk stores files under `storage/app/public` and serves them under `/storage`. The `local` disk is private. Custom local disks use `config.filesystems.add_disk` with `LocalDisk::new(root)`, optionally followed by `.mount("/path").public()`.

The framework has no per-file visibility setting. Choose the appropriate disk; the old `Visibility` argument has been removed. For S3, the bucket policy controls access, not object ACLs. The application must enable the framework's `s3` feature to use that driver.

When splitting a sitemap, chunk keys retain their directory (`maps/pages_0.xml`). Sitemap URLs resolve against the document's base URL. For the default public disk, use a base ending in `/storage` if those URLs should point at its mount. Indexes are written after chunks, but writes are not transactional and old chunks are not deleted.
