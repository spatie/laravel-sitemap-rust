---
title: Scheduled generation
weight: 1
---

Your site will probably be updated from time to time. In order to let your sitemap reflect these changes, you can run the generator periodically.

You could set up a command much like this one:

```rust
use spatie_laravel_contracts::{Command, CommandOutput, Error, Result, Runtime, resolve};
use spatie_sitemap::{SitemapConfig, SitemapGenerator};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};

struct GenerateSitemap;

impl Command for GenerateSitemap {
    fn name(&self) -> &'static str {
        "sitemap:generate"
    }

    fn run(&self, app: &dyn Runtime, _args: &[String]) -> Result<CommandOutput> {
        let url = app.config().get("app.url")
            .ok_or_else(|| Error::NotFound("app.url".into()))?;
        let url: String = serde_json::from_value(url)?;
        let public = &resolve::<SitemapConfig>(app.container())?.public_directory;

        tokio::runtime::Runtime::new()
            .map_err(|error| Error::Backend(error.to_string()))?
            .block_on(async {
                SitemapGenerator::from_runtime(app, url)?
#                   .configure_crawler(|crawler| Ok(crawler.fetcher(FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"))).respect_robots(false)))
                    .write_to_file(public.join("sitemap.xml")).await?;
                Ok::<(), spatie_sitemap::Error>(())
            })
            .map_err(|error| Error::Backend(error.to_string()))?;

        Ok(CommandOutput { exit_code: 0, stdout: String::new() })
    }
}
# use spatie_laravel_contracts::Config;
# use spatie_laravel_standin::{Application, JsonConfig};
# let output = tempfile::tempdir().unwrap();
# let mut config = JsonConfig::default();
# config.set("app.url", serde_json::json!("https://example.com")).unwrap();
# config.set("sitemap.public_directory", serde_json::json!(output.path())).unwrap();
# let mut app = Application::boot(config, &[&spatie_sitemap::SitemapServiceProvider]).unwrap();
# app.commands_mut().register(std::sync::Arc::new(GenerateSitemap)).unwrap();
# let result = app.run("sitemap:generate", &[]).unwrap();
# assert_eq!(result.exit_code, 0);
# assert!(std::fs::read_to_string(output.path().join("sitemap.xml")).unwrap().contains("https://example.com/"));
```

That command can then be scheduled daily with your command runner:

```cron
0 0 * * * /path/to/your-command-runner sitemap:generate
```
