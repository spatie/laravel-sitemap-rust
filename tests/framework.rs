use serde_json::json;
use spatie_laravel_contracts::{Config, Disk, Runtime, resolve};
use spatie_laravel_standin::{Application, JsonConfig, adapters::MemoryDisk};
use spatie_sitemap::{
    IntoResponse, Sitemap, SitemapConfig, SitemapGenerator, SitemapIndex, SitemapServiceProvider,
    Visibility,
    spatie_crawler::{FakeFetcher, FakeResponse},
};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn provider_preserves_app_config_and_resolves_independent_services_against_contracts()
-> Result {
    let mut config = JsonConfig::default();
    config.set("app.url", json!("https://example.com/app"))?;
    config.set("sitemap.request_timeout_seconds", json!(7))?;
    let app = Application::boot(config, &[&SitemapServiceProvider])?;
    assert_eq!(
        resolve::<SitemapConfig>(app.container())?.request_timeout_seconds,
        7
    );
    assert_eq!(
        app.config().get("sitemap.execute_javascript"),
        Some(json!(false))
    );
    let mut first = resolve::<Sitemap>(app.container())?;
    std::sync::Arc::get_mut(&mut first).unwrap().add("/one");
    assert!(!resolve::<Sitemap>(app.container())?.has_url("/one"));
    let response = first.to_response()?;
    assert!(String::from_utf8(response.body)?.contains("https://example.com/app/one"));
    assert!(
        resolve::<SitemapIndex>(app.container())?
            .get_tags()
            .is_empty()
    );
    assert!(resolve::<SitemapGenerator>(app.container()).is_ok());

    let fetcher = FakeFetcher::new().route("https://example.com/", FakeResponse::html("page"));
    let capture = fetcher.clone();
    let mut sitemap = SitemapGenerator::from_runtime(&app, "https://example.com")?
        .configure_crawler(move |crawler| Ok(crawler.fetcher(fetcher).respect_robots(false)))
        .get_sitemap()
        .await?;
    assert_eq!(capture.requests()[0].timeout.as_secs(), 7);
    sitemap.add("/manual");
    assert!(sitemap.render()?.contains("https://example.com/app/manual"));
    let mut disk = MemoryDisk::default();
    sitemap.write_to_disk(&mut disk, "sitemap.xml", Visibility::Public)?;
    assert_eq!(disk.visibility("sitemap.xml")?, Visibility::Public);
    assert_eq!(disk.get("sitemap.xml")?, sitemap.render()?.as_bytes());
    Ok(())
}

#[test]
fn malformed_configuration_fails_at_boot_instead_of_falling_back() -> Result {
    assert!(Application::boot(JsonConfig::default(), &[&SitemapServiceProvider]).is_err());
    for (key, value) in [
        ("sitemap.execute_javascript", json!("true")),
        ("sitemap.request_timeout_seconds", json!(-1)),
        ("sitemap.typo", json!(true)),
        ("app.url", json!(null)),
    ] {
        let mut config = JsonConfig::default();
        config.set("app.url", json!("https://example.com"))?;
        config.set(key, value)?;
        assert!(
            Application::boot(config, &[&SitemapServiceProvider]).is_err(),
            "{key}"
        );
    }
    Ok(())
}

#[test]
fn existing_disk_adapters_fail_explicit_visibility_requests_without_writing() -> Result {
    struct LegacyDisk;
    impl Disk for LegacyDisk {
        fn put(&mut self, _: &str, _: &[u8]) -> spatie_laravel_contracts::Result<()> {
            panic!("must not write without honoring visibility")
        }
        fn get(&self, _: &str) -> spatie_laravel_contracts::Result<Vec<u8>> {
            unreachable!()
        }
        fn delete(&mut self, _: &str) -> spatie_laravel_contracts::Result<()> {
            unreachable!()
        }
    }
    for visibility in [Visibility::Private, Visibility::Public] {
        assert!(
            Sitemap::new("https://example.com")?
                .write_to_disk(&mut LegacyDisk, "sitemap.xml", visibility)
                .is_err()
        );
    }
    let mut disk = MemoryDisk::default();
    disk.put_with_visibility("a.xml", b"public", Visibility::Public)?;
    disk.put("a.xml", b"private")?;
    assert_eq!(disk.visibility("a.xml")?, Visibility::Private);
    disk.delete("a.xml")?;
    assert!(disk.visibility("a.xml").is_err());
    Ok(())
}
