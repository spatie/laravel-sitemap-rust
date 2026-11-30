use crate::{Result, Sitemap, SitemapGenerator, SitemapIndex};
use laravel::{
    config::{Config, Env},
    container::{Container, Registrar},
    foundation::ServiceProvider,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Typed equivalents of the package's HTTP and rendering configuration.
/// More specialized transport behavior belongs in `configure_crawler`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SitemapConfig {
    pub execute_javascript: bool,
    pub chrome_binary_path: Option<PathBuf>,
    pub request_timeout_seconds: u64,
    pub connect_timeout_seconds: u64,
    pub allow_private_networks: bool,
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

impl SitemapGenerator {
    /// Build a crawl with the application's URL and typed sitemap configuration.
    pub fn from_config(config: &Config, url: impl AsRef<str>) -> Result<Self> {
        Ok(Self::new(url)?
            .with_base_url(&config.app.url)?
            .with_config(config.section::<SitemapConfig>().clone()))
    }
}

/// Explicit registration replaces framework-specific automatic discovery.
pub struct SitemapServiceProvider;

impl ServiceProvider for SitemapServiceProvider {
    fn config(&self, config: &mut Config, _: &Env) {
        config.set(SitemapConfig {
            public_directory: config.app.public_path(""),
            ..SitemapConfig::default()
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.bind(|app| async move { Ok(Sitemap::new(&app.config().app.url)?) });
        app.bind(|app| async move { Ok(SitemapIndex::new(&app.config().app.url)?) });
        app.bind(|app| async move {
            Ok(SitemapGenerator::from_config(
                app.config(),
                &app.config().app.url,
            )?)
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        crate::xml::base_url(&app.config().app.url)?;
        Ok(())
    }
}
