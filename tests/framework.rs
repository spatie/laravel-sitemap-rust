//! Native Laravel configuration, service resolution, storage, and model integration.

use laravel::{
    Application,
    config::database::ConnectionConfig,
    console::{Console, clap, command},
    db::sqlx::sqlite::SqliteConnectOptions,
    model::model,
    storage,
    testing::{MakesConsoleRequests, MakesHttpRequests},
};
use roxmltree::Document;
use spatie_sitemap::{
    Sitemap, SitemapConfig, SitemapGenerator, SitemapIndex, Sitemapable, service_provider,
    spatie_crawler::{FakeFetcher, FakeResponse},
    tags::Url,
};
use std::sync::Arc;

const BASE: &str = "https://example.com/app";

fn locations(xml: &str) -> Vec<String> {
    Document::parse(xml)
        .unwrap()
        .descendants()
        .filter(|node| node.has_tag_name(("http://www.sitemaps.org/schemas/sitemap/0.9", "loc")))
        .map(|node| node.text().unwrap().to_owned())
        .collect()
}

#[laravel::test]
async fn provider_uses_final_typed_config_and_transient_services() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.app.url = BASE.into();
            config
                .section_mut::<SitemapConfig>()
                .request_timeout_seconds = 7;
        })
        .create();
    app.boot().await?;
    assert_eq!(
        app.config()
            .section::<SitemapConfig>()
            .request_timeout_seconds,
        7
    );
    assert!(!app.config().section::<SitemapConfig>().execute_javascript);
    assert_eq!(
        app.config().section::<SitemapConfig>().public_directory,
        root.path().join("public")
    );
    let mut first: Arc<Sitemap> = app.resolve::<Sitemap>().await.into();
    Arc::get_mut(&mut first).unwrap().add("/one");
    assert!(!app.resolve::<Sitemap>().await.has_url("/one"));
    assert_eq!(locations(&first.render()?), [format!("{BASE}/one")]);
    assert!(app.resolve::<SitemapIndex>().await.get_tags().is_empty());
    let _: Arc<SitemapGenerator> = app.resolve::<SitemapGenerator>().await.into();
    Ok(())
}

#[laravel::test]
async fn invalid_application_url_prevents_boot() {
    let root = tempfile::tempdir().unwrap();
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.app.url = "https://example.com?query=1".into();
        })
        .create();
    assert!(app.boot().await.is_err());
}

#[laravel::test]
fn provider_reads_validated_environment_before_application_overrides() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_envs([
            ("SITEMAP_EXECUTE_JAVASCRIPT", "true"),
            ("SITEMAP_CHROME_BINARY_PATH", "/opt/chrome"),
            ("SITEMAP_REQUEST_TIMEOUT_SECONDS", "17"),
            ("SITEMAP_CONNECT_TIMEOUT_SECONDS", "3"),
            ("SITEMAP_ALLOW_PRIVATE_NETWORKS", "yes"),
            ("SITEMAP_PUBLIC_DIRECTORY", "custom-public"),
        ])
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config
                .section_mut::<SitemapConfig>()
                .request_timeout_seconds = 23;
        })
        .create();
    let config = app.config().section::<SitemapConfig>();
    assert!(config.execute_javascript);
    assert_eq!(
        config.chrome_binary_path.as_deref(),
        Some(std::path::Path::new("/opt/chrome"))
    );
    assert_eq!(config.request_timeout_seconds, 23);
    assert_eq!(config.connect_timeout_seconds, 3);
    assert!(config.allow_private_networks);
    assert_eq!(
        config.public_directory,
        std::path::Path::new("custom-public")
    );
    for (key, value) in [
        ("SITEMAP_EXECUTE_JAVASCRIPT", "maybe"),
        ("SITEMAP_REQUEST_TIMEOUT_SECONDS", "-1"),
        ("SITEMAP_CONNECT_TIMEOUT_SECONDS", "not-seconds"),
        ("SITEMAP_ALLOW_PRIVATE_NETWORKS", "sometimes"),
    ] {
        let result = Application::configure()
            .for_testing(root.path())
            .with_env(key, value)
            .with_providers(|providers| {
                providers.add(service_provider());
            })
            .try_create();
        let error = result.expect_err("invalid environment must fail startup");
        assert!(error.to_string().contains(key), "{error}");
    }
    Ok(())
}

#[laravel::test]
async fn application_can_override_the_generator_with_a_custom_crawl_profile() -> laravel::Result<()>
{
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.app.url = "https://example.com".into();
        })
        .with_services(|services| {
            services.bind(|app| async move {
                let fetcher = FakeFetcher::new()
                    .route(
                        "https://example.com/",
                        FakeResponse::html("<a href='/excluded'>No</a>"),
                    )
                    .route(
                        "https://example.com/excluded",
                        FakeResponse::html("Excluded"),
                    );
                Ok(
                    SitemapGenerator::from_config(app.config(), &app.config().app.url)?
                        .crawl_profile(|url: &url::Url| url.path() == "/")
                        .has_crawled(|url, _| Some(url.set_priority(0.4)))
                        .configure_crawler(move |crawler| {
                            Ok(crawler.fetcher(fetcher).respect_robots(false))
                        }),
                )
            });
        })
        .create();
    app.boot().await?;
    for _ in 0..2 {
        let generator: Arc<SitemapGenerator> = app.resolve::<SitemapGenerator>().await.into();
        let generator = Arc::try_unwrap(generator)
            .unwrap_or_else(|_| panic!("generator binding must remain transient"));
        let sitemap = generator.get_sitemap().await?;
        assert_eq!(locations(&sitemap.render()?), ["https://example.com/"]);
        assert_eq!(sitemap.get_tags()[0].priority, Some(0.4));
    }
    Ok(())
}

fn application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.app.url = BASE.into();
        })
        .create()
}

#[laravel::test(app = application)]
async fn index_entries_and_split_files_follow_the_application_clock(
    app: Application,
) -> laravel::Result<()> {
    // Laravel's Windows clock uses SystemTime's 100-nanosecond ticks.
    app.travel_to("2001-02-03T04:05:06.123456700Z".parse::<laravel::time::Timestamp>()?);
    app.freeze_time();
    let mut index = SitemapIndex::new("https://spatie.be")?;
    index.add("/sitemap.xml");
    let date = index.get_tags()[0].last_modification_date.unwrap();
    assert_eq!(date.to_rfc3339(), "2001-02-03T04:05:06.123456700+00:00");
    let explicit = chrono::DateTime::parse_from_rfc3339("1998-07-06T05:04:03+02:00")?;
    index
        .add(spatie_sitemap::tags::Sitemap::new("/older.xml").set_last_modification_date(explicit));
    assert_eq!(index.get_tags()[1].last_modification_date, Some(explicit));
    let disk = storage::fake("public")?;
    Sitemap::new("https://spatie.be")?
        .add_all(["/one", "/two"])
        .max_tags_per_sitemap(1)
        .write_to_disk(&storage::disk("public")?, "sitemap.xml")
        .await?;
    let xml = String::from_utf8(disk.get("sitemap.xml").await?.to_vec())?;
    assert_eq!(
        xml.matches("<lastmod>2001-02-03T04:05:06+00:00</lastmod>")
            .count(),
        2
    );
    Ok(())
}

// Ported from SitemapTest and SitemapIndexTest's Storage::fake disk writes.
#[laravel::test(app = application)]
async fn fake_disks_receive_split_sitemaps_and_indexes(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let mut sitemap = Sitemap::new(BASE)?;
    sitemap
        .add_all(["/one", "/two", "/three"])
        .max_tags_per_sitemap(2);
    sitemap
        .write_to_disk(&storage::disk("public")?, "maps/sitemap.xml")
        .await?;
    for (path, expected) in [
        (
            "maps/sitemap.xml",
            vec![
                format!("{BASE}/maps/sitemap_0.xml"),
                format!("{BASE}/maps/sitemap_1.xml"),
            ],
        ),
        (
            "maps/sitemap_0.xml",
            vec![format!("{BASE}/one"), format!("{BASE}/two")],
        ),
        ("maps/sitemap_1.xml", vec![format!("{BASE}/three")]),
    ] {
        disk.assert_exists(path).await;
        assert_eq!(
            locations(&String::from_utf8(disk.get(path).await?.to_vec())?),
            expected
        );
    }
    let mut index = SitemapIndex::new(BASE)?;
    index.add("/maps/sitemap.xml");
    index
        .write_to_disk(&storage::disk("public")?, "index.xml")
        .await?;
    disk.assert_contents("index.xml", index.render()?).await;
    disk.assert_missing("sitemap.xml").await;
    Ok(())
}

async fn sitemap_route() -> laravel::Result<Sitemap> {
    let mut sitemap = Sitemap::new(BASE)?;
    sitemap.add("/posts?a=1&b=2");
    Ok(sitemap)
}

async fn index_route() -> laravel::Result<SitemapIndex> {
    let mut index = SitemapIndex::new(BASE)?;
    index.add("/sitemap.xml");
    Ok(index)
}

async fn invalid_sitemap_route() -> laravel::Result<Sitemap> {
    let mut sitemap = Sitemap::new(BASE)?;
    sitemap.add(Url::new("/invalid").set_priority(f64::NAN));
    Ok(sitemap)
}

#[laravel::test]
async fn routes_return_xml_documents_and_render_errors_become_http_failures() -> laravel::Result<()>
{
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/sitemap.xml", sitemap_route);
                route.get("/index.xml", index_route);
                route.get("/invalid.xml", invalid_sitemap_route);
            });
        })
        .create();
    let sitemap = app.get("/sitemap.xml").await;
    sitemap
        .assert_ok()
        .assert_header("content-type", "text/xml");
    assert_eq!(
        locations(&sitemap.text()),
        [format!("{BASE}/posts?a=1&b=2")]
    );
    let index = app.get("/index.xml").await;
    index.assert_ok().assert_header("content-type", "text/xml");
    assert_eq!(locations(&index.text()), [format!("{BASE}/sitemap.xml")]);
    app.get("/invalid.xml").await.assert_status(500);
    app.post("/sitemap.xml").await.assert_status(405);
    Ok(())
}

#[laravel::test]
async fn real_disks_write_split_documents_and_enforce_their_access_policy() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    let app = Application::configure().for_testing(root.path()).create();
    app.scope(async || {
        for disk_name in ["public", "local"] {
            let disk = storage::disk(disk_name)?;
            for count in [0_usize, 2, 3, 5] {
                let mut sitemap = Sitemap::new(BASE)?;
                sitemap
                    .add_all((0..count).map(|n| format!("/post-{n}")))
                    .max_tags_per_sitemap(2)
                    .set_stylesheet("/sitemap.xsl");
                let path = format!("maps/{count}.xml");
                sitemap.write_to_disk(&disk, &path).await?;
                let xml = String::from_utf8(disk.get(&path).await?.to_vec())?;
                if count <= 2 {
                    assert_eq!(locations(&xml).len(), count);
                } else {
                    assert_eq!(
                        locations(&xml),
                        (0..count.div_ceil(2))
                            .map(|n| format!("{BASE}/maps/{count}_{n}.xml"))
                            .collect::<Vec<_>>()
                    );
                    let mut found = Vec::new();
                    for n in 0..count.div_ceil(2) {
                        let chunk = String::from_utf8(
                            disk.get(&format!("maps/{count}_{n}.xml")).await?.to_vec(),
                        )?;
                        assert!(chunk.contains("xml-stylesheet"));
                        found.extend(locations(&chunk));
                    }
                    assert_eq!(
                        found,
                        (0..count)
                            .map(|n| format!("{BASE}/post-{n}"))
                            .collect::<Vec<_>>()
                    );
                }
            }
            let mut index = SitemapIndex::new(BASE)?;
            index.add("/maps/3.xml");
            index.write_to_disk(&disk, "index.xml").await?;
            assert_eq!(disk.get("index.xml").await?, index.render()?.as_bytes());
            assert!(
                Sitemap::new(BASE)?
                    .write_to_disk(&disk, "../escape.xml")
                    .await
                    .is_err()
            );
            assert!(
                SitemapIndex::new(BASE)?
                    .write_to_disk(&disk, "../escape.xml")
                    .await
                    .is_err()
            );
        }
        Ok::<_, laravel::Error>(())
    })
    .await?;
    let public = app.get("/storage/maps/3.xml").await;
    public.assert_ok();
    assert_eq!(
        public.text(),
        std::fs::read_to_string(root.path().join("storage/app/public/maps/3.xml"))?
    );
    app.get("/storage/private/local/maps/3.xml")
        .await
        .assert_status(404);
    Ok(())
}

#[model]
/// Application-owned model used to generate sitemap entries.
pub struct Post {
    /// Database primary key.
    pub id: i64,
    /// Public route slug.
    pub slug: String,
    /// Whether this post is ready for indexing.
    pub published: bool,
}

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Vec<Url> {
        vec![Url::new(format!("/blog/{}", self.slug))]
    }
}

#[derive(clap::Parser)]
#[command(name = "sitemap:generate")]
struct GenerateSitemap;

#[command]
impl GenerateSitemap {
    async fn handle(self, app: &Application, console: &mut Console) -> laravel::Result<()> {
        let posts = Post::query()
            .filter(Post::published.eq(true))
            .order_by(Post::id)
            .get()
            .await?;
        let mut sitemap = (*app.resolve::<Sitemap>().await).clone();
        sitemap.add_models(&posts);
        sitemap
            .write_to_disk(&storage::disk("public")?, "sitemap.xml")
            .await?;
        console.line(format!("Wrote {} URLs", sitemap.get_tags().len()));
        Ok(())
    }
}

#[laravel::test]
async fn console_generates_a_served_sitemap_from_real_sqlite_models() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    // SQLx's URL serialization requires forward slashes in Windows drive paths.
    let filename = root
        .path()
        .join("sitemap")
        .to_string_lossy()
        .replace('\\', "/");
    let app = Application::configure()
        .for_testing(root.path())
        .with_env("DB_CONNECTION", "sqlite")
        .with_migrations(laravel_rust_database_macros::migrations!(
            "tests/fixtures/migrations"
        ))
        .refresh_database()
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(move |config, _| {
            config.app.url = BASE.into();
            config.database.add_connection(
                "sqlite",
                ConnectionConfig::sqlite(
                    SqliteConnectOptions::new()
                        .filename(filename)
                        .in_memory(true),
                ),
            );
        })
        .with_commands(|commands, _| {
            commands.add::<GenerateSitemap>();
        })
        .create();
    app.scope(async || {
        Post::create().slug("first-post").published(true).await?;
        Post::create().slug("draft").published(false).await?;
        Post::create().slug("last-post").published(true).await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("sitemap:generate")
        .await
        .assert_successful()
        .assert_output_contains("Wrote 2 URLs");
    let response = app.get("/storage/sitemap.xml").await;
    response.assert_ok();
    assert_eq!(
        locations(&response.text()),
        [
            format!("{BASE}/blog/first-post"),
            format!("{BASE}/blog/last-post")
        ]
    );
    Ok(())
}

#[laravel::test]
async fn generator_crawls_real_framework_routes_over_http() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let configured_base = base.clone();
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(move |config, _| {
            config.app.url = configured_base;
            config.section_mut::<SitemapConfig>().allow_private_networks = true;
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", || async {
                    laravel::axum::response::Html(
                        "<a href='/about'>About</a><a href='/missing'>Missing</a>",
                    )
                });
                route.get("/about", || async {
                    laravel::axum::response::Html("About")
                });
            });
        })
        .create();
    let config = app.config().clone();
    let server = tokio::spawn(async move {
        laravel::axum::serve(listener, app.into_router())
            .await
            .unwrap();
    });
    let sitemap = SitemapGenerator::from_config(&config, &base)?
        .get_sitemap()
        .await?;
    server.abort();
    assert_eq!(
        locations(&sitemap.render()?),
        [format!("{base}/"), format!("{base}/about")]
    );
    Ok(())
}
