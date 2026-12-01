#![doc = include_str!("../README.md")]

mod document;
mod error;
mod generator;
mod integration;
pub mod tags;
mod xml;

pub use document::{Sitemap, SitemapIndex, Sitemapable};
pub use error::{Error, InvalidInput, Result};
pub use generator::SitemapGenerator;
pub use integration::{SitemapConfig, service_provider};
pub use laravel::http::{IntoResponse, Response};
pub use spatie_crawler;

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
