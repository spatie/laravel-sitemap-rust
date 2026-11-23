use crate::{Result, Sitemap, SitemapGenerator, SitemapIndex};
use serde::{Deserialize, Serialize};
use spatie_laravel_contracts::{Lifetime, Runtime, ServiceProvider, bind, instance, resolve};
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
    pub fn from_runtime(runtime: &dyn Runtime, url: impl AsRef<str>) -> Result<Self> {
        Ok(Self::new(url)?
            .with_base_url(&resolve::<Sitemap>(runtime.container())?.base_url)?
            .with_config((*resolve::<SitemapConfig>(runtime.container())?).clone()))
    }
}

/// Explicit registration replaces framework-specific automatic discovery.
pub struct SitemapServiceProvider;

impl ServiceProvider for SitemapServiceProvider {
    fn register(&self, runtime: &mut dyn Runtime) -> spatie_laravel_contracts::Result<()> {
        runtime
            .config_mut()
            .defaults("sitemap", serde_json::to_value(SitemapConfig::default())?)
    }

    fn boot(&self, runtime: &mut dyn Runtime) -> spatie_laravel_contracts::Result<()> {
        let config: SitemapConfig =
            serde_json::from_value(runtime.config().get("sitemap").ok_or_else(|| {
                spatie_laravel_contracts::Error::NotFound("sitemap config".into())
            })?)?;
        let base = runtime
            .config()
            .get("app.url")
            .and_then(|value| value.as_str().map(str::to_owned))
            .ok_or_else(|| {
                spatie_laravel_contracts::Error::Invalid("app.url must be configured".into())
            })?;
        crate::xml::base_url(&base).map_err(framework_error)?;
        instance(runtime.container_mut(), config)?;
        let sitemap_base = base.clone();
        bind(runtime.container_mut(), Lifetime::Transient, move |_| {
            Sitemap::new(&sitemap_base).map_err(framework_error)
        })?;
        let index_base = base.clone();
        bind(runtime.container_mut(), Lifetime::Transient, move |_| {
            SitemapIndex::new(&index_base).map_err(framework_error)
        })?;
        bind(
            runtime.container_mut(),
            Lifetime::Transient,
            move |container| {
                Ok(SitemapGenerator::new(&base)
                    .map_err(framework_error)?
                    .with_base_url(&base)
                    .map_err(framework_error)?
                    .with_config((*resolve::<SitemapConfig>(container)?).clone()))
            },
        )
    }
}

fn framework_error(error: crate::Error) -> spatie_laravel_contracts::Error {
    spatie_laravel_contracts::Error::Invalid(error.to_string())
}
