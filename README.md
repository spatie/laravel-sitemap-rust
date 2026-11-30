# Generate sitemaps with ease

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-sitemap-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-sitemap-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

This package can generate a sitemap without you having to add URLs to it manually. This works by crawling your entire site.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-sitemap.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/laravel-sitemap)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer and `laravel-rust` 0.1.0. This package is not published to crates.io. Install it from Git:

```toml
[dependencies]
spatie-laravel-sitemap = { git = "https://github.com/spatie/laravel-sitemap-rust", branch = "main" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

See [installation and setup](docs/installation-setup.md) to register `service_provider()` with the application. It uses `spatie-laravel-package-tools` and reads validated `SITEMAP_*` environment defaults before application overrides. Sitemaps can be returned directly from routes and written asynchronously to `laravel::storage::Disk`.

## Usage

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .write_to_file(&path).await?;
# assert!(path.exists());
# Ok(())
# }
```

You can also create your sitemap manually:

```rust
use chrono::{Duration, Utc};
use spatie_sitemap::{Sitemap, tags::Url};
# let output = tempfile::tempdir()?;
# let path = output.path().join("sitemap.xml");

Sitemap::new("https://example.com")?
    .add(Url::new("/home")
        .set_last_modification_date(Utc::now() - Duration::days(1)))
    .write_to_file(&path)?;
# assert!(std::fs::read_to_string(path)?.contains("https://example.com/home"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Or you can have the best of both worlds by generating a sitemap and then adding more links to it:

```rust
use chrono::{Duration, Utc};
use spatie_sitemap::{SitemapGenerator, tags::Url};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let path = output.path().join("sitemap.xml");
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .get_sitemap().await?
    .add(Url::new("/extra-page")
        .set_last_modification_date(Utc::now() - Duration::days(1)))
    .write_to_file(&path)?;
# assert!(std::fs::read_to_string(path)?.contains("https://example.com/extra-page"));
# Ok(())
# }
```

### Splitting a crawl into multiple sitemaps

Sometimes you want the crawled URLs grouped into separate sitemap files (for example one for your blog and one for the rest of the site). This makes it easier to track indexing coverage per section in Google Search Console.

Pass a closure to `write_grouped_to_file`. It receives each `Url` and returns `Some(path)` for the file that URL belongs in.

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let public = output.path();
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .write_grouped_to_file(|url| Some(if url.path().starts_with("/blog") {
        public.join("sitemap-blog.xml")
    } else {
        public.join("sitemap-pages.xml")
    })).await?;
# assert!(public.join("sitemap-pages.xml").exists());
# Ok(())
# }
```

Returning `None` from the closure leaves that URL out of every sitemap.

By default no sitemap index is written. Call `sitemap_index_path` and set `public_directory` to also generate an index that references each written sitemap.

```rust
# use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let output = tempfile::tempdir()?;
# let public = output.path();
# let fetcher = FakeFetcher::new()
#     .route("https://example.com/", FakeResponse::html("<a href='/blog/post'>Post</a>"))
#     .route("https://example.com/blog/post", FakeResponse::html("Post"));
SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .public_directory(public)
    .sitemap_index_path(public.join("sitemap.xml"))
    .write_grouped_to_file(|url| Some(if url.path().starts_with("/blog") {
        public.join("sitemap-blog.xml")
    } else {
        public.join("sitemap-pages.xml")
    })).await?;
# let xml = std::fs::read_to_string(public.join("sitemap.xml"))?;
# assert!(xml.contains("https://example.com/sitemap-blog.xml"));
# assert!(xml.contains("https://example.com/sitemap-pages.xml"));
# Ok(())
# }
```

When you combine this with `max_tags_per_sitemap`, a group that exceeds the limit is split further into numbered files (`sitemap-blog_0.xml`, `sitemap-blog_1.xml`), each listed in the index.

You can also add your models directly by implementing the `Sitemapable` trait.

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

Start with [Installation & setup](docs/installation-setup.md) or read the [full guide](docs/introduction.md).

## Testing

Run `./.agents/setup`, then `./scripts/check` for formatting, strict Clippy, tests, executable documentation, rustdoc and dependency auditing. Run `./scripts/check-msrv` to test on Rust 1.99.

Integration tests use `#[laravel::test]`, `storage::fake`, real routes and disks, console commands, SQLite models, and a live HTTP crawl. They also verify application container overrides and environment validation. Disk access is configured per disk; the framework has no per-file visibility API. XML rendering uses the package's serializer and does not need a view engine.

See [all quality checks](docs/testing.md).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-sitemap-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
