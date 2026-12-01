---
title: Scheduled generation
weight: 1
---

- Register an async application command with Laravel's console and scheduler.
- Use the application's runtime rather than creating a nested Tokio runtime:

```rust
use laravel::{Application, console::{Console, clap, command}};
use spatie_sitemap::{SitemapConfig, SitemapGenerator, service_provider};
# use spatie_sitemap::spatie_crawler::{FakeFetcher, FakeResponse};

#[derive(clap::Parser)]
#[command(name = "sitemap:generate")]
struct GenerateSitemap;

#[command]
impl GenerateSitemap {
    async fn handle(self, app: &Application, console: &mut Console) -> laravel::Result<()> {
        let output = &app.config().section::<SitemapConfig>().public_directory;
        SitemapGenerator::from_config(app.config(), &app.config().app.url)?
#           .configure_crawler(|crawler| Ok(crawler.fetcher(FakeFetcher::new().route("https://example.com/", FakeResponse::html("Home"))).respect_robots(false)))
            .write_to_file(output.join("sitemap.xml")).await?;
        console.line("Sitemap generated");
        Ok(())
    }
}

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# use laravel::testing::MakesConsoleRequests;
# let root = tempfile::tempdir()?;
# std::fs::create_dir(root.path().join("public"))?;
# let public = root.path().join("public");
let app = Application::configure()
#   .for_testing(root.path())
    .with_providers(|providers| { providers.add(service_provider()); })
#   .with_config(move |config, _| {
#       config.app.url = "https://example.com".into();
#       config.section_mut::<SitemapConfig>().public_directory = public;
#   })
    .with_commands(|commands, _| { commands.add::<GenerateSitemap>(); })
    .with_schedule(|schedule, _| {
        schedule.command("sitemap:generate").daily_at("02:00");
    })
    .create();
# app.command("sitemap:generate").await.assert_successful().assert_output_contains("Sitemap generated");
# assert!(root.path().join("public/sitemap.xml").exists());
# Ok(())
# }
```

Run the application's `schedule:run` command every minute in production, or `schedule:work` locally. Laravel runs the registered command when it is due. Make sure `public_directory` exists and points to the directory your web server serves.
