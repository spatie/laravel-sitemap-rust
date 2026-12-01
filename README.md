# Generate sitemaps with ease

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-sitemap-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-sitemap-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

Generate XML sitemaps by crawling a website, adding URLs manually, or combining both.

- Add images, videos, news articles, and language alternates.
- Split large sitemaps or group pages into separate files with a sitemap index.
- Return XML from Laravel routes, write to storage disks, and add application models.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-sitemap.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/laravel-sitemap)

We invest a lot of resources into creating [open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We also appreciate postcards from your hometown. You'll find our address on [our contact page](https://spatie.be/about-us). We publish received postcards on [our postcard wall](https://spatie.be/open-source/postcards).

## Installation

- Requires Rust 1.99 or newer and `laravel-rust` 0.1.0.
- Install from Git. The package is not published to crates.io.

```toml
[dependencies]
spatie-laravel-sitemap = { git = "https://github.com/spatie/laravel-sitemap-rust", branch = "main" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

- Import the library as `spatie_sitemap`.
- Register `service_provider()` to use application configuration and fresh container services. See [installation and setup](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/installation-setup.md).

## Usage

### Create a sitemap

```rust
use spatie_sitemap::{Sitemap, tags::Url};

let mut sitemap = Sitemap::new("https://example.com")?;
sitemap
    .add("/")
    .add(Url::new("/about").set_priority(0.8));

let xml = sitemap.render()?;
# assert!(xml.contains("https://example.com/about"));
# Ok::<(), spatie_sitemap::Error>(())
```

- The first entry for each URL wins. Blank URLs are ignored.
- Documents use mutable fluent methods. Tag builders consume and return the tag.
- Use `write_to_file(path)` or `write_to_disk(&disk, path).await` to save XML.

### Crawl a site

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"));

let mut sitemap = SitemapGenerator::new("https://example.com")?
#   .configure_crawler(|crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
    .get_sitemap().await?;

sitemap.add("/extra-page");
let xml = sitemap.render()?;
# assert!(xml.contains("https://example.com/extra-page"));
# assert!(xml.contains("<loc>https://example.com/</loc>"));
# Ok(())
# }
```

- Crawls stay on the seed's host and respect robots.txt by default.
- Private network access and JavaScript rendering are disabled by default.
- Each generator runs once. Create another generator for the next crawl.
- Validation and file operations return `Result`. Match `Error::Invalid(InvalidInput::...)` for input errors. See [handling errors](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/advanced-usage/handling-errors.md).

## Guides

- [Create sitemaps manually](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/creating-sitemaps/manually-creating-a-sitemap.md) or [generate them by crawling](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/creating-sitemaps/generating-a-sitemap.md).
- [Filter URLs](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/customizing-the-crawler/filtering-urls.md) and [configure the crawler](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/customizing-the-crawler/configuring-the-crawler.md).
- [Split large sitemaps](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/creating-sitemaps/splitting-large-sitemaps.md), [group URLs](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/creating-sitemaps/grouping-urls-into-multiple-sitemaps.md), or [create an index](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/creating-sitemaps/creating-a-sitemap-index.md).
- Add [images](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/adding-content-to-urls/images.md), [videos](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/adding-content-to-urls/videos.md), [news](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/adding-content-to-urls/news.md), and [alternates](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/adding-content-to-urls/alternates.md).
- Add [application models](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/adding-content-to-urls/sitemapable-models.md), [return a response](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/creating-sitemaps/returning-a-response.md), and [write to disks](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/advanced-usage/writing-to-disks.md).
- [Schedule generation](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/advanced-usage/scheduled-generation.md) in your application.

## Testing

- Run `./.agents/setup` to install development tools and fetch dependencies.
- Run `./scripts/check` for rustfmt, strict Clippy, public API tests, recursive guide doctests, warning-free rustdoc, and dependency auditing.
- Run `./scripts/check-msrv` to test on Rust 1.99.
- Read [testing](https://github.com/spatie/laravel-sitemap-rust/blob/main/docs/testing.md) for optional browser checks and runtime requirements.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

## Security vulnerabilities

Report vulnerabilities privately using [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-sitemap-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
