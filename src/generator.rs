use crate::{
    Error, Result, Sitemap, SitemapConfig, SitemapIndex,
    document::{chunk_path, write_files},
    tags::Url,
};
use spatie_crawler::{
    CrawlEvent, CrawlPolicy, Crawler, CrawlerBuilder, HttpFetcher, NativeBrowserRenderer, Page,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

type ConfigureCrawler = Box<dyn FnOnce(CrawlerBuilder) -> Result<CrawlerBuilder> + Send + Sync>;
type HasCrawled = Box<dyn FnMut(Url, &Page) -> Vec<Url> + Send + Sync>;

pub struct SitemapGenerator {
    seed: url::Url,
    base_url: Option<String>,
    config: SitemapConfig,
    concurrency: usize,
    maximum_crawl_count: Option<usize>,
    maximum_tags: usize,
    sitemap_index_path: Option<PathBuf>,
    should_crawl: Option<Arc<dyn CrawlPolicy>>,
    profile: Option<Arc<dyn CrawlPolicy>>,
    has_crawled: HasCrawled,
    configure: Option<ConfigureCrawler>,
}

impl SitemapGenerator {
    pub fn new(url: impl AsRef<str>) -> Result<Self> {
        let seed = url::Url::parse(url.as_ref())?;
        Crawler::builder(seed.as_str())?;
        Ok(Self {
            seed,
            base_url: None,
            config: SitemapConfig::default(),
            concurrency: 10,
            maximum_crawl_count: None,
            maximum_tags: 0,
            sitemap_index_path: None,
            should_crawl: None,
            profile: None,
            has_crawled: Box::new(|url, _| vec![url]),
            configure: None,
        })
    }

    pub fn with_config(mut self, config: SitemapConfig) -> Self {
        self.config = config;
        self
    }

    pub fn with_base_url(mut self, base_url: impl AsRef<str>) -> Result<Self> {
        self.base_url = Some(crate::xml::base_url(base_url.as_ref())?);
        Ok(self)
    }

    pub fn set_url(mut self, url: impl AsRef<str>) -> Result<Self> {
        let seed = url::Url::parse(url.as_ref())?;
        Crawler::builder(seed.as_str())?;
        self.seed = seed;
        Ok(self)
    }
    pub fn set_concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }
    pub fn set_maximum_crawl_count(mut self, count: usize) -> Self {
        self.maximum_crawl_count = Some(count);
        self
    }
    pub fn max_tags_per_sitemap(mut self, maximum: usize) -> Self {
        self.maximum_tags = maximum;
        self
    }
    pub fn sitemap_index_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.sitemap_index_path = Some(path.into());
        self
    }
    pub fn public_directory(mut self, path: impl Into<PathBuf>) -> Self {
        self.config.public_directory = path.into();
        self
    }

    pub fn should_crawl(mut self, policy: impl CrawlPolicy + 'static) -> Self {
        self.should_crawl = Some(Arc::new(policy));
        self
    }
    /// Replace the default same-host policy, e.g. to include selected subdomains.
    pub fn crawl_profile(mut self, profile: impl CrawlPolicy + 'static) -> Self {
        self.profile = Some(Arc::new(profile));
        self
    }

    /// Return `Some(url)`, `None`, or a `Vec<Url>` to edit, exclude, or expand a page.
    pub fn has_crawled<F, I>(mut self, mut callback: F) -> Self
    where
        F: FnMut(Url, &Page) -> I + Send + Sync + 'static,
        I: IntoIterator<Item = Url>,
    {
        self.has_crawled = Box::new(move |url, page| callback(url, page).into_iter().collect());
        self
    }

    pub fn configure_crawler(
        mut self,
        callback: impl FnOnce(CrawlerBuilder) -> Result<CrawlerBuilder> + Send + Sync + 'static,
    ) -> Self {
        self.configure = Some(Box::new(callback));
        self
    }

    /// Consume this crawl; repeated calls cannot accidentally accumulate old results.
    /// All accepted tags are returned, even when file splitting is enabled.
    pub async fn get_sitemap(mut self) -> Result<Sitemap> {
        let base_url = self
            .base_url
            .take()
            .unwrap_or_else(|| self.seed.origin().ascii_serialization());
        let mut sitemap = Sitemap::new(base_url)?;
        sitemap.max_tags_per_sitemap(self.maximum_tags);
        let host = self.seed.host_str().map(str::to_owned);
        let profile = self.profile.take();
        let filter = self.should_crawl.take();
        let fetcher = HttpFetcher::builder()
            .allow_private_networks(self.config.allow_private_networks)
            .connect_timeout(Duration::from_secs(self.config.connect_timeout_seconds))
            .build()?;
        let mut crawler = Crawler::builder(self.seed.as_str())?
            .fetcher(fetcher)
            .concurrency(self.concurrency)
            .request_timeout(Duration::from_secs(self.config.request_timeout_seconds))
            // Scope is decided here rather than by the crawler's stricter same-origin default.
            .allow_external_links(true)
            .should_crawl(move |url: &url::Url| {
                profile.as_ref().map_or_else(
                    || url.host_str() == host.as_deref(),
                    |policy| policy.should_crawl(url),
                ) && filter
                    .as_ref()
                    .is_none_or(|policy| policy.should_crawl(url))
            });
        if let Some(maximum) = self.maximum_crawl_count {
            crawler = crawler.max_pages(maximum);
        }
        if self.config.execute_javascript {
            let mut renderer = NativeBrowserRenderer::trusted_network(self.concurrency)?;
            if let Some(path) = self.config.chrome_binary_path {
                renderer = renderer.executable(path);
            }
            crawler = crawler.renderer(renderer);
        }
        if let Some(configure) = self.configure {
            crawler = configure(crawler)?;
        }
        let mut crawl = crawler.build()?.crawl();
        while let Some(event) = crawl.next().await {
            match event {
                CrawlEvent::Page { page, .. } if page.is_successful() => {
                    sitemap.add_all((self.has_crawled)(Url::new(page.url.as_str()), &page));
                }
                CrawlEvent::Finished {
                    error: Some(error), ..
                } => return Err(Error::Generation(error)),
                _ => {}
            }
        }
        Ok(sitemap)
    }

    pub async fn write_to_file(self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let url_path = to_url_path(&self.config.public_directory, path)?;
        let sitemap = self.get_sitemap().await?;
        write_files(sitemap.files(path, &url_path, true)?)
    }

    /// A missing/empty path excludes a URL. An optional index lists every final chunk.
    pub async fn write_grouped_to_file(
        self,
        mut determine_path: impl FnMut(&Url) -> Option<PathBuf>,
    ) -> Result<()> {
        let index_path = self.sitemap_index_path.clone();
        let public_directory = self.config.public_directory.clone();
        let sitemap = self.get_sitemap().await?;
        let mut groups: BTreeMap<PathBuf, Sitemap> = BTreeMap::new();
        for tag in &sitemap.tags {
            if let Some(path) = determine_path(tag).filter(|path| !path.as_os_str().is_empty()) {
                let group = match groups.entry(path) {
                    std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        entry.insert(Sitemap::new(&sitemap.base_url)?)
                    }
                };
                group.add(tag.clone());
            }
        }
        let mut index = SitemapIndex::new(&sitemap.base_url)?;
        let mut files = Vec::new();
        for (path, group) in groups {
            if sitemap.maximum_tags > 0 && group.tags.len() > sitemap.maximum_tags {
                for (number, chunk) in group.tags.chunks(sitemap.maximum_tags).enumerate() {
                    let path = chunk_path(&path, number)?;
                    let mut part = Sitemap::new(&sitemap.base_url)?;
                    part.add_all(chunk.iter().cloned());
                    index.add(to_url_path(&public_directory, &path)?);
                    files.push((path, part.render()?));
                }
            } else {
                index.add(to_url_path(&public_directory, &path)?);
                files.push((path, group.render()?));
            }
        }
        if let Some(path) = index_path {
            files.push((path, index.render()?));
        }
        write_files(files)
    }
}

fn to_url_path(public_directory: &Path, path: &Path) -> Result<String> {
    let absolute_path = std::path::absolute(path)?;
    let public_directory = std::path::absolute(public_directory)?;
    let relative = absolute_path
        .strip_prefix(public_directory)
        .ok()
        .or_else(|| path.file_name().map(Path::new))
        .ok_or_else(|| Error::Invalid("output needs a filename".into()))?;
    Ok(format!(
        "/{}",
        relative.to_string_lossy().replace('\\', "/")
    ))
}
