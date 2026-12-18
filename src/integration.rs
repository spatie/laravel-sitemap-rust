use crate::{Result, Sitemap, SitemapGenerator, SitemapIndex};
use laravel::{
    config::{Config, Env},
    foundation::ServiceProvider,
};
use serde::{Deserialize, Serialize};
use spatie_package_tools::Package;
use std::path::PathBuf;

/// Typed equivalents of the package's HTTP and rendering configuration.
/// More specialized transport behavior belongs in `configure_crawler`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SitemapConfig {
    /// Render pages in Chromium. Only enable this on trusted networks.
    pub execute_javascript: bool,
    /// Browser executable override; `None` uses crawler discovery.
    pub chrome_binary_path: Option<PathBuf>,
    /// Per-request timeout in seconds; defaults to ten seconds.
    pub request_timeout_seconds: u64,
    /// Connection timeout in seconds; defaults to ten seconds.
    pub connect_timeout_seconds: u64,
    /// Permit private network requests. Disabled by default.
    pub allow_private_networks: bool,
    /// Public output root; the provider uses the application's public directory.
    pub public_directory: PathBuf,
}

impl Default for SitemapConfig {
    fn default() -> Self {
        Self {
            execute_javascript: false,
            chrome_binary_path: None,
            request_timeout_seconds: 10,
            connect_timeout_seconds: 10,
            allow_private_networks: false,
            public_directory: "public".into(),
        }
    }
}

impl SitemapConfig {
    /// Read package defaults using Laravel's validated environment parser.
    pub fn from_env(config: &Config, env: &Env) -> Self {
        Self {
            execute_javascript: env.get("SITEMAP_EXECUTE_JAVASCRIPT").unwrap_or(false),
            chrome_binary_path: env.get("SITEMAP_CHROME_BINARY_PATH"),
            request_timeout_seconds: env.get("SITEMAP_REQUEST_TIMEOUT_SECONDS").unwrap_or(10),
            connect_timeout_seconds: env.get("SITEMAP_CONNECT_TIMEOUT_SECONDS").unwrap_or(10),
            allow_private_networks: env.get("SITEMAP_ALLOW_PRIVATE_NETWORKS").unwrap_or(false),
            public_directory: env
                .get("SITEMAP_PUBLIC_DIRECTORY")
                .unwrap_or_else(|| config.app.public_path("")),
        }
    }
}

impl SitemapGenerator {
    /// Build a crawl with the application's URL and typed sitemap configuration.
    ///
    /// # Errors
    /// Returns an error if the crawl URL or application base URL is invalid.
    pub fn from_config(config: &Config, url: impl AsRef<str>) -> Result<Self> {
        Ok(Self::new(url)?
            .with_base_url(&config.app.url)?
            .with_config(config.section::<SitemapConfig>().clone()))
    }
}

/// Register typed configuration, fresh documents and generators, and base URL validation.
/// Application configuration and service bindings can override the package defaults.
pub fn service_provider() -> impl ServiceProvider {
    Package::<SitemapConfig>::new("sitemap")
        .config(|config, env| {
            config.set(SitemapConfig::from_env(config, env));
        })
        .register(|app| {
            app.bind(|app| async move { Ok(Sitemap::new(&app.config().app.url)?) });
            app.bind(|app| async move { Ok(SitemapIndex::new(&app.config().app.url)?) });
            app.bind(|app| async move {
                Ok(SitemapGenerator::from_config(
                    app.config(),
                    &app.config().app.url,
                )?)
            });
        })
        .boot(|app| async move {
            crate::xml::base_url(&app.config().app.url)?;
            Ok(())
        })
}
