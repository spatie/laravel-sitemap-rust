//! Crawling, filtering, grouping, and writing through the public generator API.

use spatie_sitemap::{
    Error, InvalidInput, SitemapGenerator,
    spatie_crawler::{FakeFetcher, FakeResponse},
    tags::Url,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;
const BASE: &str = "https://site.test";

fn fixture() -> FakeFetcher {
    FakeFetcher::new()
        .route("https://site.test/robots.txt", FakeResponse::new("User-agent: *\nDisallow: /blocked\n"))
        .route("https://site.test/", FakeResponse::html("<a href='/blog/a'>a</a><a href='/contact'>contact</a><a href='/blocked'>blocked</a><a href='/broken'>broken</a><a href='https://other.test/'>external</a><a href='https://sub.site.test/'>subdomain</a>"))
        .route("https://site.test/blog/a", FakeResponse::html("<a href='/blog/b'>b</a><a href='/'>home</a>"))
        .route("https://site.test/blog/b", FakeResponse::html("done"))
        .route("https://site.test/contact", FakeResponse::html("<a href='/contact/child'>child</a>"))
        .route("https://site.test/contact/child", FakeResponse::html("done"))
        .route("https://site.test/blocked", FakeResponse::html("done"))
        .route("https://site.test/broken", FakeResponse::html("not found").status(404))
        .route("https://sub.site.test/robots.txt", FakeResponse::new("").status(404))
        .route("https://sub.site.test/", FakeResponse::html("done"))
}

fn generator(fetcher: FakeFetcher) -> SitemapGenerator {
    SitemapGenerator::new(BASE)
        .unwrap()
        .set_concurrency(1)
        .configure_crawler(move |crawler| Ok(crawler.fetcher(fetcher).retries(0)))
}

fn locations(xml: &str) -> Vec<String> {
    roxmltree::Document::parse(xml)
        .unwrap()
        .descendants()
        .filter(|node| node.has_tag_name(("http://www.sitemaps.org/schemas/sitemap/0.9", "loc")))
        .map(|node| node.text().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn successful_pages_robots_same_host_and_failed_pages_match_the_package_contract() -> Result {
    let fetcher = fixture();
    let sitemap = generator(fetcher.clone()).get_sitemap().await?;
    let mut urls = sitemap
        .get_tags()
        .iter()
        .map(|tag| tag.url.as_str())
        .collect::<Vec<_>>();
    urls.sort_unstable();
    assert_eq!(
        urls,
        [
            "https://site.test/",
            "https://site.test/blog/a",
            "https://site.test/blog/b",
            "https://site.test/contact",
            "https://site.test/contact/child"
        ]
    );
    assert!(
        fetcher
            .requests()
            .iter()
            .any(|request| request.url.path() == "/robots.txt")
    );
    assert!(
        !fetcher
            .requests()
            .iter()
            .any(|request| request.url.path() == "/blocked"
                || request.url.host_str() != Some("site.test"))
    );
    Ok(())
}

#[tokio::test]
async fn should_crawl_prevents_discovery_but_has_crawled_only_filters_output() -> Result {
    let fetcher = fixture();
    let sitemap = generator(fetcher.clone())
        .should_crawl(|url: &url::Url| url.path() != "/contact")
        .has_crawled(|url, page| {
            assert_eq!(url.url, page.url.as_str());
            if url.path() == "/blog/a" {
                return None;
            }
            Some(url.set_priority(0.6))
        })
        .get_sitemap()
        .await?;
    assert!(!sitemap.has_url("https://site.test/contact"));
    assert!(!sitemap.has_url("https://site.test/contact/child"));
    assert!(!sitemap.has_url("https://site.test/blog/a"));
    assert!(sitemap.has_url("https://site.test/blog/b"));
    assert_eq!(
        sitemap
            .get_url("https://site.test/blog/b")
            .unwrap()
            .priority,
        Some(0.6)
    );
    assert!(
        !fetcher
            .requests()
            .iter()
            .any(|request| request.url.path().starts_with("/contact"))
    );
    Ok(())
}

#[tokio::test]
async fn callbacks_can_expand_a_page_into_several_entries_and_get_sitemap_returns_all_chunks()
-> Result {
    let sitemap = generator(fixture())
        .max_tags_per_sitemap(1)
        .has_crawled(|url, _| vec![url.clone(), url.set_url("/manual")])
        .get_sitemap()
        .await?;
    assert_eq!(sitemap.get_tags().len(), 6);
    assert!(sitemap.has_url("/manual"));
    assert_eq!(locations(&sitemap.render()?).len(), 6);
    Ok(())
}

#[tokio::test]
async fn custom_profile_can_replace_same_host_scope_and_filters_still_apply() -> Result {
    let sitemap = generator(fixture())
        .crawl_profile(|url: &url::Url| {
            url.host_str()
                .is_some_and(|host| host == "site.test" || host == "sub.site.test")
        })
        .should_crawl(|url: &url::Url| url.path() == "/")
        .get_sitemap()
        .await?;
    assert_eq!(sitemap.get_tags().len(), 2);
    assert!(sitemap.has_url("https://sub.site.test/"));
    Ok(())
}

#[tokio::test]
async fn configure_crawler_can_ignore_robots_limit_depth_and_pass_request_options() -> Result {
    let fetcher = fixture();
    let received = Arc::new(Mutex::new(Vec::new()));
    let capture = received.clone();
    let captured_fetcher = fetcher.clone();
    let sitemap = SitemapGenerator::new(BASE)?
        .set_concurrency(1)
        .configure_crawler(move |crawler| {
            Ok(crawler
                .fetcher(captured_fetcher)
                .respect_robots(false)
                .max_depth(1)
                .retries(0)
                .header("x-example", "sitemap")
                .on_event(move |event| {
                    if let spatie_sitemap::spatie_crawler::CrawlEvent::Failed { url, .. } = event {
                        capture.lock().unwrap().push(url.url.to_string());
                    }
                }))
        })
        .get_sitemap()
        .await?;
    assert!(sitemap.has_url("https://site.test/blocked"));
    assert!(!sitemap.has_url("https://site.test/blog/b"));
    assert_eq!(*received.lock().unwrap(), ["https://site.test/broken"]);
    assert!(
        fetcher
            .requests()
            .iter()
            .all(|request| request.headers["x-example"] == "sitemap")
    );
    Ok(())
}

#[tokio::test]
async fn maximum_crawl_count_includes_seed_and_zero_makes_no_page_requests() -> Result {
    for maximum in [0, 1, 2] {
        let sitemap = generator(fixture())
            .set_maximum_crawl_count(maximum)
            .get_sitemap()
            .await?;
        assert_eq!(sitemap.get_tags().len(), maximum);
    }
    Ok(())
}

#[tokio::test]
async fn generator_writes_an_index_at_and_below_limit_without_losing_urls() -> Result {
    let directory = tempfile::tempdir()?;
    for (attempts, count) in [(0, 0_usize), (1, 1), (2, 2), (3, 3), (6, 5)] {
        let path = directory.path().join("index.xml");
        generator(fixture())
            .set_maximum_crawl_count(attempts)
            .max_tags_per_sitemap(2)
            .public_directory(directory.path())
            .write_to_file(&path)
            .await?;
        let index = std::fs::read_to_string(path)?;
        let urls = locations(&index);
        assert_eq!(urls.len(), count.max(1).div_ceil(2));
        let mut total = 0;
        for (number, url) in urls.iter().enumerate() {
            assert_eq!(url, &format!("https://site.test/index_{number}.xml"));
            let xml =
                std::fs::read_to_string(directory.path().join(format!("index_{number}.xml")))?;
            let size = locations(&xml).len();
            assert!(size <= 2);
            total += size;
        }
        assert_eq!(total, count);
    }
    Ok(())
}

#[tokio::test]
async fn grouping_filters_urls_splits_only_overflowing_groups_and_indexes_nested_paths() -> Result {
    let directory = tempfile::tempdir()?;
    std::fs::create_dir(directory.path().join("maps"))?;
    let blog = directory.path().join("maps/blog.xml");
    let pages = directory.path().join("maps/pages.xml");
    let index = directory.path().join("index.xml");
    generator(fixture())
        .has_crawled(|url, _| Some(url.set_priority(0.6).add_image("/cover.jpg")))
        .max_tags_per_sitemap(1)
        .public_directory(directory.path())
        .sitemap_index_path(&index)
        .write_grouped_to_file(|url| {
            if url.path().starts_with("/contact") {
                return None;
            }
            Some(if url.segment(1) == Some("blog") {
                blog.clone()
            } else {
                pages.clone()
            })
        })
        .await?;
    assert!(!blog.exists());
    assert_eq!(
        locations(&std::fs::read_to_string(&pages)?),
        ["https://site.test/"]
    );
    let first_chunk = std::fs::read_to_string(directory.path().join("maps/blog_0.xml"))?;
    assert_eq!(locations(&first_chunk), ["https://site.test/blog/a"]);
    let document = roxmltree::Document::parse(&first_chunk)?;
    assert!(document.descendants().any(|node| {
        node.has_tag_name(("http://www.sitemaps.org/schemas/sitemap/0.9", "priority"))
            && node.text() == Some("0.6")
    }));
    assert!(document.descendants().any(|node| {
        node.has_tag_name(("http://www.google.com/schemas/sitemap-image/1.1", "loc"))
            && node.text() == Some("https://site.test/cover.jpg")
    }));
    assert_eq!(
        locations(&std::fs::read_to_string(
            directory.path().join("maps/blog_1.xml")
        )?),
        ["https://site.test/blog/b"]
    );
    assert_eq!(
        locations(&std::fs::read_to_string(index)?),
        [
            "https://site.test/maps/blog_0.xml",
            "https://site.test/maps/blog_1.xml",
            "https://site.test/maps/pages.xml"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn grouping_without_an_index_and_empty_paths_exclude_output() -> Result {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("pages.xml");
    generator(fixture())
        .write_grouped_to_file(|url| (url.path() == "/").then(|| path.clone()))
        .await?;
    assert_eq!(std::fs::read_dir(directory.path())?.count(), 1);
    assert_eq!(
        locations(&std::fs::read_to_string(path)?),
        ["https://site.test/"]
    );
    generator(fixture())
        .write_grouped_to_file(|_| Some(PathBuf::new()))
        .await?;
    assert_eq!(std::fs::read_dir(directory.path())?.count(), 1);
    Ok(())
}

#[tokio::test]
async fn colliding_group_chunk_or_index_paths_fail_before_writing_anything() -> Result {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("pages.xml");
    let error = generator(fixture())
        .sitemap_index_path(&path)
        .write_grouped_to_file(|_| Some(path.clone()))
        .await
        .unwrap_err();
    assert!(
        matches!(error, Error::Invalid(InvalidInput::OutputCollision(output)) if output == path)
    );
    assert_eq!(std::fs::read_dir(directory.path())?.count(), 0);
    let chunk = directory.path().join("pages_0.xml");
    let error = generator(fixture())
        .max_tags_per_sitemap(1)
        .write_grouped_to_file(|url| {
            Some(if url.path() == "/" {
                chunk.clone()
            } else {
                path.clone()
            })
        })
        .await
        .unwrap_err();
    assert!(
        matches!(error, Error::Invalid(InvalidInput::OutputCollision(output)) if output == chunk)
    );
    assert_eq!(std::fs::read_dir(directory.path())?.count(), 0);
    Ok(())
}

#[tokio::test]
async fn invalid_crawler_configuration_and_callback_errors_propagate() -> Result {
    assert!(SitemapGenerator::new("ftp://site.test").is_err());
    assert!(generator(fixture()).set_url("relative").is_err());
    assert!(
        generator(fixture())
            .set_concurrency(0)
            .get_sitemap()
            .await
            .is_err()
    );
    assert!(
        SitemapGenerator::new(BASE)?
            .configure_crawler(|_| Err(std::io::Error::other("callback failed").into()))
            .get_sitemap()
            .await
            .is_err()
    );
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("failed.xml");
    let error = SitemapGenerator::new(BASE)?
        .crawl_profile(|_: &url::Url| true)
        .configure_crawler(|crawler| Ok(crawler.fetcher(fixture()).max_origins(1)))
        .write_to_file(&path)
        .await
        .unwrap_err();
    assert!(matches!(error, spatie_sitemap::Error::Generation(_)));
    assert!(error.to_string().contains("maximum distinct origins"));
    assert!(!path.exists());
    Ok(())
}

#[tokio::test]
async fn set_url_replaces_seed_and_single_file_output_can_be_augmented() -> Result {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("single.xml");
    let mut sitemap = generator(fixture())
        .set_url("https://site.test/blog/a")?
        .get_sitemap()
        .await?;
    assert!(sitemap.has_url("https://site.test/blog/b"));
    sitemap.add(Url::new("/extra")).write_to_file(&path)?;
    assert!(locations(&std::fs::read_to_string(path)?).contains(&"https://site.test/extra".into()));
    Ok(())
}
