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
