---
title: Writing to disks
weight: 2
---

You can use one of your available filesystem disks to write the sitemap to. Pass the disk adapter to `write_to_disk`:

```rust
use spatie_sitemap::{SitemapGenerator, Visibility};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# use spatie_laravel_standin::adapters::MemoryDisk;
# use spatie_laravel_contracts::Disk;
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let mut disk = MemoryDisk::default();
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .get_sitemap().await?
    .write_to_disk(&mut disk, "sitemap.xml", Visibility::Private)?;
# assert_eq!(disk.visibility("sitemap.xml")?, Visibility::Private);
# Ok(())
# }
```

You may need to set the file visibility on one of your sitemaps. For example, if you are writing a sitemap to S3 that you want to be publicly available. Set the visibility to `Visibility::Public`:

```rust
use spatie_sitemap::{SitemapGenerator, Visibility};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# use spatie_laravel_standin::adapters::MemoryDisk;
# use spatie_laravel_contracts::Disk;
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let mut disk = MemoryDisk::default();
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .get_sitemap().await?
    .write_to_disk(&mut disk, "sitemap.xml", Visibility::Public)?;
# assert_eq!(disk.visibility("sitemap.xml")?, Visibility::Public);
# Ok(())
# }
```

A sitemap index can also be written to a disk:

```rust
use spatie_sitemap::{SitemapIndex, Visibility};
# use spatie_laravel_standin::adapters::MemoryDisk;
# use spatie_laravel_contracts::Disk;
# let mut disk = MemoryDisk::default();

SitemapIndex::new("https://example.com")?
    .add("/pages_sitemap.xml")
    .add("/posts_sitemap.xml")
    .write_to_disk(&mut disk, "sitemap.xml", Visibility::Private)?;
# assert!(!disk.get("sitemap.xml")?.is_empty());
# Ok::<(), Box<dyn std::error::Error>>(())
```
