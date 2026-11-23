#![doc = include_str!("../README.md")]

mod document;
mod generator;
mod integration;
pub mod tags;
mod xml;

pub use document::{Sitemap, SitemapIndex, Sitemapable};
pub use generator::SitemapGenerator;
pub use integration::{SitemapConfig, SitemapServiceProvider};
pub use spatie_crawler;
pub use spatie_laravel_contracts::{IntoResponse, Response, Visibility};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid sitemap input: {0}")]
    Invalid(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Framework(#[from] spatie_laravel_contracts::Error),
    #[error(transparent)]
    Crawl(#[from] spatie_crawler::Error),
    #[error("crawl failed: {0}")]
    Generation(String),
    #[error(transparent)]
    Url(#[from] url::ParseError),
}

#[cfg(doctest)]
mod guide {
    #[doc = include_str!("../docs/introduction.md")]
    mod introduction {}
    #[doc = include_str!("../docs/installation-setup.md")]
    mod installation {}
    #[doc = include_str!("../docs/creating-sitemaps/manually-creating-a-sitemap.md")]
    mod manual {}
    #[doc = include_str!("../docs/creating-sitemaps/generating-a-sitemap.md")]
    mod generation {}
    #[doc = include_str!("../docs/creating-sitemaps/creating-a-sitemap-index.md")]
    mod indexes {}
    #[doc = include_str!("../docs/creating-sitemaps/splitting-large-sitemaps.md")]
    mod splitting {}
    #[doc = include_str!("../docs/creating-sitemaps/grouping-urls-into-multiple-sitemaps.md")]
    mod grouping {}
    #[doc = include_str!("../docs/creating-sitemaps/adding-an-xsl-stylesheet.md")]
    mod stylesheets {}
    #[doc = include_str!("../docs/creating-sitemaps/returning-a-response.md")]
    mod responses {}
    #[doc = include_str!("../docs/creating-sitemaps/sorting-urls.md")]
    mod sorting {}
    #[doc = include_str!("../docs/adding-content-to-urls/alternates.md")]
    mod alternates {}
    #[doc = include_str!("../docs/adding-content-to-urls/images.md")]
    mod images {}
    #[doc = include_str!("../docs/adding-content-to-urls/videos.md")]
    mod videos {}
    #[doc = include_str!("../docs/adding-content-to-urls/news.md")]
    mod news {}
    #[doc = include_str!("../docs/adding-content-to-urls/sitemapable-models.md")]
    mod models {}
    #[doc = include_str!("../docs/customizing-the-crawler/filtering-urls.md")]
    mod filtering {}
    #[doc = include_str!("../docs/customizing-the-crawler/crawl-profiles.md")]
    mod profiles {}
    #[doc = include_str!("../docs/customizing-the-crawler/configuring-the-crawler.md")]
    mod crawler {}
    #[doc = include_str!("../docs/advanced-usage/writing-to-disks.md")]
    mod disks {}
    #[doc = include_str!("../docs/advanced-usage/scheduled-generation.md")]
    mod scheduling {}
}
