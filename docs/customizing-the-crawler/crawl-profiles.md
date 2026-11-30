---
title: Crawl profiles
weight: 1
---

You can create a custom crawl profile by implementing the crawler's `CrawlPolicy` trait and customizing the `should_crawl` method for full control over what URL, domain, or subdomain should be crawled:

```rust
use spatie_sitemap::spatie_crawler::CrawlPolicy;

struct CustomCrawlProfile;

impl CrawlPolicy for CustomCrawlProfile {
    fn should_crawl(&self, url: &url::Url) -> bool {
        if url.host_str() != Some("localhost") {
            return false;
        }

        url.path() == "/"
    }
}
# assert!(CustomCrawlProfile.should_crawl(&url::Url::parse("http://localhost/").unwrap()));
# assert!(!CustomCrawlProfile.should_crawl(&url::Url::parse("http://localhost/blog").unwrap()));
# assert!(!CustomCrawlProfile.should_crawl(&url::Url::parse("https://example.com/").unwrap()));
```

Register your `CustomCrawlProfile` with `crawl_profile`:

```rust
use spatie_sitemap::SitemapGenerator;
# use spatie_sitemap::spatie_crawler::CrawlPolicy;
# struct CustomCrawlProfile;
# impl CrawlPolicy for CustomCrawlProfile {
#     fn should_crawl(&self, url: &url::Url) -> bool {
#         url.host_str() == Some("localhost") && url.path() == "/"
#     }
# }

let generator = SitemapGenerator::new("https://example.com")?
    .crawl_profile(CustomCrawlProfile);
# let _ = generator;
# Ok::<(), spatie_sitemap::Error>(())
```

## Application-wide profiles

Override the provider's transient binding to apply a profile to every generator the application resolves. Laravel runs application service registration after package registration.

```rust
use laravel::Application;
use spatie_sitemap::{SitemapGenerator, service_provider};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let root = tempfile::tempdir()?;

let app = Application::configure()
#   .for_testing(root.path())
    .with_providers(|providers| { providers.add(service_provider()); })
#   .with_config(|config, _| { config.app.url = "https://example.com".into(); })
    .with_services(|services| {
        services.bind(|app| async move {
            Ok(SitemapGenerator::from_config(app.config(), &app.config().app.url)?
                .crawl_profile(|url: &url::Url| {
                    url.host_str() == Some("example.com") && !url.path().starts_with("/private")
                })
#               .configure_crawler(|crawler| Ok(crawler.respect_robots(false).fetcher(FakeFetcher::new()
#                   .route("https://example.com/", FakeResponse::html("<a href='/private'>Private</a>"))
#                   .route("https://example.com/private", FakeResponse::html("Private")))))
            )
        });
    })
    .create();
# app.boot().await?;
# let generator: std::sync::Arc<SitemapGenerator> = app.resolve::<SitemapGenerator>().await.into();
# let generator = std::sync::Arc::try_unwrap(generator).unwrap_or_else(|_| panic!("expected transient binding"));
# let sitemap = generator.get_sitemap().await?;
# assert_eq!(sitemap.get_tags().len(), 1);
# assert!(!sitemap.has_url("https://example.com/private"));
# Ok(())
# }
```

Use `bind`, not `singleton`: crawling consumes a generator and each run needs fresh callback state. A custom profile replaces same-host filtering, so include your host restrictions in it. `should_crawl` still applies in addition to the profile.
