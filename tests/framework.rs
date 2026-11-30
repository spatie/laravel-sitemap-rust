use laravel::{
    Application,
    console::{Console, clap, command},
    model::model,
    storage,
    testing::{MakesConsoleRequests, MakesHttpRequests},
};
use roxmltree::Document;
use spatie_sitemap::{
    Sitemap, SitemapConfig, SitemapGenerator, SitemapIndex, SitemapServiceProvider, Sitemapable,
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

#[tokio::test]
async fn provider_uses_final_typed_config_and_transient_services() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(SitemapServiceProvider);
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

#[tokio::test]
async fn invalid_application_url_prevents_boot() {
    let root = tempfile::tempdir().unwrap();
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(SitemapServiceProvider);
        })
        .with_config(|config, _| {
            config.app.url = "https://example.com?query=1".into();
        })
        .create();
    assert!(app.boot().await.is_err());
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

#[tokio::test]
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

#[tokio::test]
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
pub struct Post {
    pub id: i64,
    pub slug: String,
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

#[tokio::test]
async fn console_generates_a_served_sitemap_from_real_sqlite_models() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(SitemapServiceProvider);
        })
        .with_config(|config, _| {
            config.app.url = BASE.into();
        })
        .with_commands(|commands, _| {
            commands.add::<GenerateSitemap>();
        })
        .create();
    app.scope(async || {
        laravel::db::connection("sqlite")?
            .schema()
            .create("posts", |table| {
                table.id();
                table.string("slug");
                table.boolean("published");
            })
            .await?;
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

#[tokio::test]
async fn generator_crawls_real_framework_routes_over_http() -> laravel::Result<()> {
    let root = tempfile::tempdir()?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let configured_base = base.clone();
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(SitemapServiceProvider);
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
