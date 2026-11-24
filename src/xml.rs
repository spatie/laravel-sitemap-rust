use crate::{
    Error, Result,
    tags::{self, VideoLocation},
};

pub(crate) fn base_url(value: &str) -> Result<String> {
    let parsed = url::Url::parse(value)?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(Error::Invalid(
            "base URL must be HTTP(S), without credentials, query or fragment".into(),
        ));
    }
    Ok(parsed.as_str().trim_end_matches('/').into())
}

fn absolute(base: &str, value: &str) -> String {
    if value.starts_with("http://") || value.starts_with("https://") || value.starts_with("//") {
        return value.into();
    }
    format!("{base}/{}", value.trim_start_matches('/'))
}

fn escape(value: &str) -> Result<String> {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            '\r' => escaped.push_str("&#13;"),
            '\n' => escaped.push_str("&#10;"),
            '\t' => escaped.push_str("&#9;"),
            '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}' => {
                escaped.push(character)
            }
            _ => {
                return Err(Error::Invalid(
                    "text contains a character forbidden in XML 1.0".into(),
                ));
            }
        }
    }
    Ok(escaped)
}

fn element(xml: &mut String, name: &str, value: &str) -> Result<()> {
    xml.push_str(&format!("<{name}>{}</{name}>\n", escape(value)?));
    Ok(())
}

fn options(
    xml: &mut String,
    namespace: &str,
    values: &tags::Options,
    relationship: Option<&str>,
) -> Result<()> {
    for (key, value) in values {
        let mut characters = key.chars();
        if !characters
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            || !characters.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err(Error::Invalid(format!("invalid XML option name: {key}")));
        }
        let attribute =
            relationship.map_or(String::new(), |value| format!(" relationship=\"{value}\""));
        xml.push_str(&format!(
            "<{namespace}:{key}{attribute}>{}</{namespace}:{key}>\n",
            escape(value)?
        ));
    }
    Ok(())
}

fn declaration(stylesheet: Option<&str>) -> Result<String> {
    let mut xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".to_owned();
    if let Some(stylesheet) = stylesheet.filter(|url| !url.is_empty()) {
        xml.push_str(&format!(
            "<?xml-stylesheet type=\"text/xsl\" href=\"{}\"?>\n",
            escape(stylesheet)?
        ));
    }
    Ok(xml)
}

pub(crate) fn sitemap(base: &str, stylesheet: Option<&str>, tags: &[tags::Url]) -> Result<String> {
    let mut xml = declaration(stylesheet)?;
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\" xmlns:video=\"http://www.google.com/schemas/sitemap-video/1.1\" xmlns:news=\"http://www.google.com/schemas/sitemap-news/0.9\">\n");
    for tag in tags {
        xml.push_str("<url>\n");
        element(&mut xml, "loc", &absolute(base, &tag.url))?;
        for alternate in &tag.alternates {
            xml.push_str(&format!(
                "<xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\" />\n",
                escape(&alternate.locale)?,
                escape(&absolute(base, &alternate.url))?
            ));
        }
        if let Some(date) = tag.last_modification_date {
            element(
                &mut xml,
                "lastmod",
                &date.to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
            )?;
        }
        if let Some(frequency) = tag.change_frequency {
            element(&mut xml, "changefreq", frequency.as_str())?;
        }
        if let Some(priority) = tag.priority {
            if !priority.is_finite() {
                return Err(Error::Invalid("priority must be finite".into()));
            }
            element(
                &mut xml,
                "priority",
                &format!("{:.1}", priority.clamp(0.0, 1.0)),
            )?;
        }
        for image in &tag.images {
            xml.push_str("<image:image>\n");
            if !image.url.is_empty() {
                element(&mut xml, "image:loc", &absolute(base, &image.url))?;
            }
            for (name, value) in [
                ("caption", &image.caption),
                ("geo_location", &image.geo_location),
                ("title", &image.title),
                ("license", &image.license),
            ] {
                if !value.is_empty() {
                    element(&mut xml, &format!("image:{name}"), value)?;
                }
            }
            xml.push_str("</image:image>\n");
        }
        for video in &tag.videos {
            xml.push_str("<video:video>\n");
            element(&mut xml, "video:thumbnail_loc", &video.thumbnail_loc)?;
            element(&mut xml, "video:title", &video.title)?;
            element(&mut xml, "video:description", &video.description)?;
            match &video.location {
                VideoLocation::Content(content) => element(&mut xml, "video:content_loc", content)?,
                VideoLocation::Player(player) => element(&mut xml, "video:player_loc", player)?,
                VideoLocation::Both { content, player } => {
                    element(&mut xml, "video:content_loc", content)?;
                    element(&mut xml, "video:player_loc", player)?;
                }
            }
            options(&mut xml, "video", &video.options, None)?;
            options(&mut xml, "video", &video.allow, Some("allow"))?;
            options(&mut xml, "video", &video.deny, Some("deny"))?;
            for value in video.tags.iter().take(32) {
                element(&mut xml, "video:tag", value)?;
            }
            xml.push_str("</video:video>\n");
        }
        for news in &tag.news {
            xml.push_str("<news:news>\n<news:publication>\n");
            element(&mut xml, "news:name", &news.name)?;
            element(&mut xml, "news:language", &news.language)?;
            xml.push_str("</news:publication>\n");
            element(&mut xml, "news:title", &news.title)?;
            element(
                &mut xml,
                "news:publication_date",
                &news
                    .publication_date
                    .to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
            )?;
            options(&mut xml, "news", &news.options, None)?;
            xml.push_str("</news:news>\n");
        }
        xml.push_str("</url>\n");
    }
    xml.push_str("</urlset>\n");
    Ok(xml)
}

pub(crate) fn index(
    base: &str,
    stylesheet: Option<&str>,
    tags: &[tags::Sitemap],
) -> Result<String> {
    let mut xml = declaration(stylesheet)?;
    xml.push_str("<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for tag in tags {
        xml.push_str("<sitemap>\n");
        if !tag.url.is_empty() {
            element(&mut xml, "loc", &absolute(base, &tag.url))?;
        }
        if let Some(date) = tag.last_modification_date {
            element(
                &mut xml,
                "lastmod",
                &date.to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
            )?;
        }
        xml.push_str("</sitemap>\n");
    }
    xml.push_str("</sitemapindex>\n");
    Ok(xml)
}
