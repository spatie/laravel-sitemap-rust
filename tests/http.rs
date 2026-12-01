//! Live HTTP crawling and optional native browser integration.

use spatie_sitemap::{SitemapConfig, SitemapGenerator, spatie_crawler::CrawlEvent};
use std::sync::{Arc, Mutex};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::{JoinHandle, JoinSet},
};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

struct Site {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
    task: JoinHandle<()>,
}

impl Drop for Site {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Site {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let capture = requests.clone();
        let task = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            while let Ok((mut socket, _)) = listener.accept().await {
                let capture = capture.clone();
                connections.spawn(async move {
                let mut request = Vec::new();
                let mut buffer = [0; 4096];
                while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                    let Ok(size) = socket.read(&mut buffer).await else {
                        break;
                    };
                    if size == 0 {
                        break;
                    }
                    request.extend_from_slice(&buffer[..size]);
                }
                let request = String::from_utf8_lossy(&request);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                capture.lock().unwrap().push(path.to_owned());
                let (status, headers, body) = match path {
                    "/robots.txt" => (
                        "200 OK",
                        "Content-Type: text/plain\r\n",
                        "User-agent: *\nDisallow: /blocked\n",
                    ),
                    "/" => (
                        "200 OK",
                        "Content-Type: text/html\r\n",
                        "<a href='/old'>redirect</a><a href='/blocked'>blocked</a><a href='/missing'>missing</a>",
                    ),
                    "/old" => ("302 Found", "Location: /page\r\n", "redirect"),
                    "/page" => (
                        "200 OK",
                        "Content-Type: text/html\r\nX-Fixture: final\r\n",
                        "<a href='/child?x=1&amp;y=2'>child</a>",
                    ),
                    "/child?x=1&y=2" | "/blocked" | "/dynamic" => {
                        ("200 OK", "Content-Type: text/html\r\n", "done")
                    }
                    "/js" => (
                        "200 OK",
                        "Content-Type: text/html\r\n",
                        "<html><body><script>document.body.insertAdjacentHTML('beforeend', '<a id=\"dynamic\" href=\"/dynamic\">dynamic</a>')</script></body></html>",
                    ),
                    _ => ("404 Not Found", "Content-Type: text/html\r\n", "missing"),
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
                });
                while connections.try_join_next().is_some() {}
            }
        });
        Self {
            base,
            requests,
            task,
        }
    }
}

#[tokio::test]
async fn real_http_crawl_follows_redirects_robots_queries_and_exposes_response_headers() -> Result {
    let site = Site::start().await;
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("sitemap.xml");
    let sitemap = SitemapGenerator::new(&site.base)?
        .with_config(SitemapConfig {
            allow_private_networks: true,
            ..Default::default()
        })
        .set_concurrency(2)
        .has_crawled(|url, page| {
            if url.path() == "/old" {
                assert_eq!(page.final_url.path(), "/page");
                assert_eq!(page.headers["x-fixture"], "final");
                assert_eq!(page.redirects.len(), 1);
            }
            Some(url)
        })
        .get_sitemap()
        .await?;
    assert_eq!(sitemap.get_tags().len(), 3);
    assert!(sitemap.has_url(&format!("{}/old", site.base)));
    assert!(sitemap.has_url(&format!("{}/child?x=1&y=2", site.base)));
    sitemap.write_to_file(&path)?;
    let xml = std::fs::read_to_string(path)?;
    let document = roxmltree::Document::parse(&xml)?;
    assert_eq!(document.descendants().filter(|node| node.has_tag_name(("http://www.sitemaps.org/schemas/sitemap/0.9", "url"))).count(), 3);
    assert!(xml.contains("/child?x=1&amp;y=2"));
    assert!(!site.requests.lock().unwrap().contains(&"/blocked".into()));
    assert!(site.requests.lock().unwrap().contains(&"/page".into()));
    Ok(())
}

#[tokio::test]
async fn private_networks_are_opt_in_and_missing_browser_errors_are_observable() -> Result {
    let site = Site::start().await;
    let failed = Arc::new(Mutex::new(Vec::new()));
    let capture = failed.clone();
    let sitemap = SitemapGenerator::new(&site.base)?
        .configure_crawler(move |crawler| {
            Ok(crawler
                .retries(0)
                .respect_robots(false)
                .on_event(move |event| {
                    if let CrawlEvent::Failed { error, .. } = event {
                        capture.lock().unwrap().push(error.clone());
                    }
                }))
        })
        .get_sitemap()
        .await?;
    assert!(sitemap.get_tags().is_empty());
    assert!(site.requests.lock().unwrap().is_empty());
    assert_eq!(failed.lock().unwrap().len(), 1);
    let capture = failed.clone();
    let sitemap = SitemapGenerator::new(format!("{}/js", site.base))?
        .with_config(SitemapConfig {
            allow_private_networks: true,
            execute_javascript: true,
            chrome_binary_path: Some("/nonexistent/sitemap-test-browser".into()),
            ..Default::default()
        })
        .configure_crawler(move |crawler| {
            Ok(crawler
                .retries(0)
                .respect_robots(false)
                .on_event(move |event| {
                    if let CrawlEvent::Failed { error, .. } = event {
                        capture.lock().unwrap().push(error.clone());
                    }
                }))
        })
        .get_sitemap()
        .await?;
    assert!(sitemap.get_tags().is_empty());
    assert!(failed.lock().unwrap().last().unwrap().contains("Chromium"));
    Ok(())
}

#[tokio::test]
#[ignore = "requires SITEMAP_CHROME and an isolated trusted browser network"]
async fn native_javascript_discovers_a_link_absent_from_static_html() -> Result {
    let chrome = std::env::var("SITEMAP_CHROME")?;
    let site = Site::start().await;
    let plain = SitemapGenerator::new(format!("{}/js", site.base))?
        .with_config(SitemapConfig {
            allow_private_networks: true,
            ..Default::default()
        })
        .get_sitemap()
        .await?;
    assert_eq!(plain.get_tags().len(), 1);
    assert!(!plain.has_url(&format!("{}/dynamic", site.base)));
    let failures = Arc::new(Mutex::new(Vec::new()));
    let captured = failures.clone();
    let rendered = SitemapGenerator::new(format!("{}/js", site.base))?
        .with_config(SitemapConfig {
            allow_private_networks: true,
            execute_javascript: true,
            chrome_binary_path: Some(chrome.clone().into()),
            ..Default::default()
        })
        .configure_crawler(move |mut crawler| {
            if std::env::var_os("SITEMAP_CHROME_NO_SANDBOX").is_some() {
                crawler = crawler.renderer(
                    spatie_sitemap::spatie_crawler::NativeBrowserRenderer::trusted_network(1)?
                        .executable(chrome)
                        .chromium_sandbox(false),
                );
            }
            Ok(crawler.retries(0).on_event(move |event| {
                if let CrawlEvent::Failed { error, .. } = event {
                    captured.lock().unwrap().push(error.clone());
                }
            }))
        })
        .get_sitemap()
        .await?;
    let failures = failures.lock().unwrap().clone();
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(rendered.get_tags().len(), 2);
    assert!(rendered.has_url(&format!("{}/dynamic", site.base)));
    Ok(())
}
