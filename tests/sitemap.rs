use chrono::DateTime;
use roxmltree::Document;
use spatie_laravel_contracts::Disk;
use spatie_laravel_standin::adapters::MemoryDisk;
use spatie_sitemap::{
    IntoResponse, Sitemap, SitemapIndex, Sitemapable, Visibility,
    tags::{self, ChangeFrequency, Image, News, Url, Video, VideoLocation},
};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;
const BASE: &str = "https://example.com/application";
const SITEMAP: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";
const IMAGE: &str = "http://www.google.com/schemas/sitemap-image/1.1";
const VIDEO: &str = "http://www.google.com/schemas/sitemap-video/1.1";
const NEWS: &str = "http://www.google.com/schemas/sitemap-news/0.9";

fn values(xml: &str, namespace: &str, name: &str) -> Vec<String> {
    let document = Document::parse(xml).unwrap();
    document
        .descendants()
        .filter(|node| node.has_tag_name((namespace, name)))
        .map(|node| node.text().unwrap_or("").to_owned())
        .collect()
}

#[test]
fn manual_urls_models_deduplication_lookup_and_case_sensitive_sort() -> Result {
    struct Post;
    impl Sitemapable for Post {
        fn to_sitemap_tag(&self) -> Vec<Url> {
            vec!["blog/1".into(), Url::new("/blog/2"), " ".into()]
        }
    }
    let mut sitemap = Sitemap::new(BASE)?;
    sitemap
        .add_all(["/zebra", "/apple", "/BANANA", "/Zebra", "", "   "])
        .add(Url::new("/apple").set_priority(0.7))
        .add_sitemapable(&Post)
        .add_models([&Post])
        .sort();
    assert_eq!(
        sitemap
            .get_tags()
            .iter()
            .map(|tag| tag.url.as_str())
            .collect::<Vec<_>>(),
        ["/BANANA", "/Zebra", "/apple", "/blog/2", "/zebra", "blog/1"]
    );
    assert!(sitemap.has_url("/apple"));
    assert_eq!(sitemap.get_url("/apple").unwrap().priority, None);
    assert!(sitemap.get_url("/absent").is_none());
    assert_eq!(
        values(&sitemap.render()?, SITEMAP, "loc")[0],
        "https://example.com/application/BANANA"
    );
    Ok(())
}

#[test]
fn base_urls_are_normalized_before_resolving_relative_entries() -> Result {
    let base = " HTTPS://EXAMPLE.COM/my app/ ";
    let expected = ["https://example.com/my%20app/page"];
    assert_eq!(
        values(&Sitemap::new(base)?.add("/page").render()?, SITEMAP, "loc"),
        expected
    );
    assert_eq!(
        values(
            &SitemapIndex::new(base)?.add("/page").render()?,
            SITEMAP,
            "loc"
        ),
        expected
    );
    Ok(())
}

#[test]
fn empty_documents_and_responses_have_correct_namespaces_and_bytes() -> Result {
    let sitemap = Sitemap::new(BASE)?;
    let index = SitemapIndex::new(BASE)?;
    for (xml, response, root) in [
        (sitemap.render()?, sitemap.to_response()?, "urlset"),
        (index.render()?, index.to_response()?, "sitemapindex"),
    ] {
        assert!(
            Document::parse(&xml)?
                .root_element()
                .has_tag_name((SITEMAP, root))
        );
        assert_eq!(response.status, 200);
        assert_eq!(response.headers["content-type"], "text/xml");
        assert_eq!(response.body, xml.as_bytes());
    }
    Ok(())
}

#[test]
fn all_metadata_round_trips_with_namespaces_and_escaped_text() -> Result {
    let date = DateTime::parse_from_rfc3339("2026-04-03T02:01:00+02:30")?;
    let text = "Crème & <tea> \"yes\" 'ok'\r\n\t🦀";
    let video = Video::new(
        "https://media.test/thumb?a=1&b=2",
        text,
        text,
        VideoLocation::Both {
            content: "https://media.test/movie.mp4".into(),
            player: "https://media.test/player".into(),
        },
    )
    .set_options(
        [
            ("family_friendly".into(), "yes".into()),
            ("duration".into(), "125".into()),
        ]
        .into(),
    )
    .set_allow([("platform".into(), "web mobile".into())].into())
    .set_deny([("restriction".into(), "CA".into())].into())
    .set_tags((0..35).map(|number| format!("tag-{number}")));
    let news = News::new(text, "nl", text, date).set_options(
        [
            ("access".into(), News::OPTION_ACCESS_SUB.into()),
            ("genres".into(), News::OPTION_GENRES_BLOG.into()),
        ]
        .into(),
    );
    let tag = Url::new("/search?a=1&b=<2>")
        .set_last_modification_date(date)
        .set_change_frequency(ChangeFrequency::Yearly)
        .set_priority(0.0)
        .add_alternate("/thuis?a=1&b=2", "nl\"<")
        .add_image(
            Image::new("/image.jpg?a=1&b=2")
                .set_caption(text)
                .set_geo_location("Gent, België")
                .set_title(text)
                .set_license("https://license.test/?a&b"),
        )
        .add_video(video)
        .add_news(news);
    let mut sitemap = Sitemap::new(BASE)?;
    let xml = sitemap
        .add(tag)
        .set_stylesheet("/sitemap.xsl?a=1&b=\"?>")
        .render()?;
    let document = Document::parse(&xml)?;
    assert_eq!(
        values(&xml, SITEMAP, "loc"),
        ["https://example.com/application/search?a=1&b=<2>"]
    );
    assert_eq!(
        values(&xml, SITEMAP, "lastmod"),
        ["2026-04-03T02:01:00+02:30"]
    );
    assert_eq!(values(&xml, SITEMAP, "changefreq"), ["yearly"]);
    assert_eq!(values(&xml, SITEMAP, "priority"), ["0.0"]);
    let alternate = document
        .descendants()
        .find(|node| node.has_tag_name(("http://www.w3.org/1999/xhtml", "link")))
        .unwrap();
    assert_eq!(alternate.attribute("hreflang"), Some("nl\"<"));
    assert_eq!(
        alternate.attribute("href"),
        Some("https://example.com/application/thuis?a=1&b=2")
    );
    assert_eq!(
        values(&xml, IMAGE, "loc"),
        ["https://example.com/application/image.jpg?a=1&b=2"]
    );
    assert_eq!(values(&xml, IMAGE, "caption"), [text]);
    assert_eq!(values(&xml, IMAGE, "geo_location"), ["Gent, België"]);
    assert_eq!(values(&xml, IMAGE, "title"), [text]);
    assert_eq!(
        values(&xml, IMAGE, "license"),
        ["https://license.test/?a&b"]
    );
    assert_eq!(values(&xml, VIDEO, "title"), [text]);
    assert_eq!(values(&xml, VIDEO, "description"), [text]);
    assert_eq!(
        values(&xml, VIDEO, "thumbnail_loc"),
        ["https://media.test/thumb?a=1&b=2"]
    );
    assert_eq!(
        values(&xml, VIDEO, "content_loc"),
        ["https://media.test/movie.mp4"]
    );
    assert_eq!(
        values(&xml, VIDEO, "player_loc"),
        ["https://media.test/player"]
    );
    assert_eq!(values(&xml, VIDEO, "family_friendly"), ["yes"]);
    assert_eq!(values(&xml, VIDEO, "duration"), ["125"]);
    assert_eq!(
        values(&xml, VIDEO, "tag"),
        (0..32)
            .map(|number| format!("tag-{number}"))
            .collect::<Vec<_>>()
    );
    for (name, relation, text) in [
        ("platform", "allow", "web mobile"),
        ("restriction", "deny", "CA"),
    ] {
        let node = document
            .descendants()
            .find(|node| node.has_tag_name((VIDEO, name)))
            .unwrap();
        assert_eq!(node.attribute("relationship"), Some(relation));
        assert_eq!(node.text(), Some(text));
    }
    assert_eq!(values(&xml, NEWS, "name"), [text]);
    assert_eq!(values(&xml, NEWS, "language"), ["nl"]);
    assert_eq!(values(&xml, NEWS, "title"), [text]);
    assert_eq!(
        values(&xml, NEWS, "publication_date"),
        ["2026-04-03T02:01:00+02:30"]
    );
    assert_eq!(values(&xml, NEWS, "access"), ["Subscription"]);
    assert_eq!(values(&xml, NEWS, "genres"), ["Blog"]);
    assert!(xml.contains("href=\"/sitemap.xsl?a=1&amp;b=&quot;?&gt;\""));
    Ok(())
}

#[test]
fn video_accepts_each_location_variant_and_limits_even_directly_assigned_tags() -> Result {
    for (location, content, player) in [
        (VideoLocation::Content("movie".into()), 1, 0),
        (VideoLocation::Player("player".into()), 0, 1),
    ] {
        let mut video = Video::new("thumb", "title", "description", location);
        video.tags = (0..34).map(|n| n.to_string()).collect();
        let xml = Sitemap::new(BASE)?
            .add(Url::new("/").add_video(video))
            .render()?;
        assert_eq!(values(&xml, VIDEO, "content_loc").len(), content);
        assert_eq!(values(&xml, VIDEO, "player_loc").len(), player);
        assert_eq!(values(&xml, VIDEO, "tag").len(), 32);
    }
    Ok(())
}

#[test]
fn priorities_clamp_and_frequency_variants_render_as_protocol_values() -> Result {
    for (value, expected) in [(-0.4, "0.0"), (0.0, "0.0"), (0.26, "0.3"), (1.4, "1.0")] {
        assert_eq!(
            values(
                &Sitemap::new(BASE)?
                    .add(Url::new("/").set_priority(value))
                    .render()?,
                SITEMAP,
                "priority"
            ),
            [expected]
        );
    }
    for (frequency, expected) in [
        (ChangeFrequency::Always, "always"),
        (ChangeFrequency::Hourly, "hourly"),
        (ChangeFrequency::Daily, "daily"),
        (ChangeFrequency::Weekly, "weekly"),
        (ChangeFrequency::Monthly, "monthly"),
        (ChangeFrequency::Yearly, "yearly"),
        (ChangeFrequency::Never, "never"),
    ] {
        assert_eq!(
            values(
                &Sitemap::new(BASE)?
                    .add(Url::new("/").set_change_frequency(frequency))
                    .render()?,
                SITEMAP,
                "changefreq"
            ),
            [expected]
        );
    }
    Ok(())
}

#[test]
fn invalid_xml_and_element_names_fail_before_files_are_written() -> Result {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("sitemap.xml");
    for invalid in ["bad\0text", "bad\u{b}text", "bad\u{fffe}text"] {
        assert!(
            Sitemap::new(BASE)?
                .add(invalid)
                .write_to_file(&path)
                .is_err()
        );
        assert!(!path.exists());
    }
    for key in ["bad><injected", "a:b", "9bad", "", "with space"] {
        let news = News::new("Name", "en", "Title", chrono::Utc::now())
            .set_options([(key.into(), "value".into())].into());
        assert!(
            Sitemap::new(BASE)?
                .add(Url::new("/").add_news(news))
                .render()
                .is_err()
        );
    }
    assert!(
        Sitemap::new(BASE)?
            .add(Url::new("/").set_priority(f64::NAN))
            .render()
            .is_err()
    );
    Ok(())
}

#[test]
fn paths_ignore_authorities_queries_fragments_and_empty_segments() {
    for (url, path, segments) in [
        ("https://site.test/a//b/?x=/c#d", "/a//b/", vec!["a", "b"]),
        ("https://site.test?q=/b", "", vec![]),
        ("relative/a", "relative/a", vec!["relative", "a"]),
        ("//site.test/a#b", "/a", vec!["a"]),
        ("/", "/", vec![]),
    ] {
        let tag = Url::new(url);
        assert_eq!(tag.path(), path);
        assert_eq!(tag.segments(), segments);
        assert_eq!(tag.segment(0), None);
        assert_eq!(tag.segment(1), segments.first().copied());
        assert_eq!(tag.segment(3), None);
        assert_eq!(tags::Sitemap::new(url).path(), path);
    }
}

#[test]
fn split_files_preserve_all_urls_stylesheets_and_visibility_at_both_boundaries() -> Result {
    for count in [0, 2, 3, 5] {
        let directory = tempfile::tempdir()?;
        let mut sitemap = Sitemap::new("https://example.com")?;
        sitemap
            .add_all((0..count).map(|number| format!("/page-{number}")))
            .add("/page-0")
            .set_stylesheet("/sitemap.xsl")
            .max_tags_per_sitemap(2);
        let actual_count = count.max(1);
        sitemap.write_to_file(directory.path().join("sitemap.xml"))?;
        let mut disk = MemoryDisk::default();
        for visibility in [Visibility::Public, Visibility::Private] {
            sitemap.write_to_disk(&mut disk, "maps/sitemap.xml", visibility)?;
            assert_eq!(disk.visibility("maps/sitemap.xml")?, visibility);
            let index = String::from_utf8(disk.get("maps/sitemap.xml")?)?;
            if actual_count <= 2 {
                assert_eq!(values(&index, SITEMAP, "loc").len(), actual_count);
                assert!(!directory.path().join("sitemap_0.xml").exists());
                continue;
            }
            let chunks = actual_count.div_ceil(2);
            assert_eq!(
                values(&index, SITEMAP, "loc"),
                (0..chunks)
                    .map(|n| format!("https://example.com/maps/sitemap_{n}.xml"))
                    .collect::<Vec<_>>()
            );
            assert!(index.contains("xml-stylesheet"));
            let mut found = Vec::new();
            for number in 0..chunks {
                let key = format!("maps/sitemap_{number}.xml");
                let xml = String::from_utf8(disk.get(&key)?)?;
                assert_eq!(disk.visibility(&key)?, visibility);
                assert!(xml.contains("xml-stylesheet"));
                assert_eq!(
                    xml,
                    std::fs::read_to_string(
                        directory.path().join(format!("sitemap_{number}.xml"))
                    )?
                );
                let urls = values(&xml, SITEMAP, "loc");
                assert!(urls.len() <= 2);
                found.extend(urls);
            }
            assert_eq!(
                found,
                (0..count)
                    .map(|n| format!("https://example.com/page-{n}"))
                    .collect::<Vec<_>>()
            );
        }
    }
    Ok(())
}

#[test]
fn extensionless_output_splits_without_overwriting_chunks_and_zero_disables_splitting() -> Result {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("sitemap");
    let mut sitemap = Sitemap::new(BASE)?;
    sitemap
        .add_all(["/one", "/two"])
        .max_tags_per_sitemap(1)
        .write_to_file(&path)?;
    assert!(directory.path().join("sitemap_0.xml").exists());
    assert!(directory.path().join("sitemap_1.xml").exists());
    assert!(std::fs::read_to_string(&path)?.contains("<sitemapindex"));
    sitemap.max_tags_per_sitemap(0).write_to_file(&path)?;
    assert_eq!(
        values(&std::fs::read_to_string(path)?, SITEMAP, "loc").len(),
        2
    );
    Ok(())
}

#[test]
fn index_entries_dates_duplicates_lookup_storage_and_stylesheets() -> Result {
    let directory = tempfile::tempdir()?;
    let date = DateTime::parse_from_rfc3339("2025-01-02T03:04:05-06:00")?;
    let mut index = SitemapIndex::new(BASE)?;
    index
        .add(tags::Sitemap::new("/first.xml").set_last_modification_date(date))
        .add("https://elsewhere.test/second.xml")
        .add("/first.xml")
        .set_stylesheet("/index.xsl");
    assert!(index.has_sitemap("/first.xml"));
    assert_eq!(
        index
            .get_sitemap("/first.xml")
            .unwrap()
            .last_modification_date,
        Some(date)
    );
    assert!(index.get_sitemap("missing").is_none());
    let xml = index.render()?;
    assert_eq!(
        values(&xml, SITEMAP, "loc"),
        [
            "https://example.com/application/first.xml",
            "https://elsewhere.test/second.xml",
            "https://example.com/application/first.xml"
        ]
    );
    assert_eq!(
        values(&xml, SITEMAP, "lastmod")[0],
        "2025-01-02T03:04:05-06:00"
    );
    assert!(xml.contains("href=\"/index.xsl\""));
    index.write_to_file(directory.path().join("index.xml"))?;
    let mut disk = MemoryDisk::default();
    for visibility in [Visibility::Private, Visibility::Public] {
        index.write_to_disk(&mut disk, "index.xml", visibility)?;
        assert_eq!(disk.get("index.xml")?, xml.as_bytes());
        assert_eq!(disk.visibility("index.xml")?, visibility);
    }
    assert_eq!(
        std::fs::read_to_string(directory.path().join("index.xml"))?,
        xml
    );
    Ok(())
}

#[test]
fn io_and_storage_errors_propagate_and_invalid_bases_are_rejected() -> Result {
    let directory = tempfile::tempdir()?;
    assert!(Sitemap::new(BASE)?.write_to_file(directory.path()).is_err());
    assert!(
        SitemapIndex::new(BASE)?
            .write_to_file(directory.path())
            .is_err()
    );
    assert!(
        Sitemap::new(BASE)?
            .write_to_disk(&mut MemoryDisk::default(), "../escape", Visibility::Private)
            .is_err()
    );
    for base in [
        "relative",
        "ftp://site.test",
        "https://name:pass@site.test",
        "https://site.test?q=1",
        "https://site.test#part",
    ] {
        assert!(Sitemap::new(base).is_err());
        assert!(SitemapIndex::new(base).is_err());
    }
    Ok(())
}
