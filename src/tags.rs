//! Sitemap entries and their optional metadata. Fields remain editable before rendering.

use chrono::{DateTime, FixedOffset, TimeZone, Utc};
use std::collections::BTreeMap;

pub type Options = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeFrequency {
    Always,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    Never,
}

impl ChangeFrequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hourly => "hourly",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
            Self::Never => "never",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Url {
    pub url: String,
    pub last_modification_date: Option<DateTime<FixedOffset>>,
    pub change_frequency: Option<ChangeFrequency>,
    pub priority: Option<f64>,
    pub alternates: Vec<Alternate>,
    pub images: Vec<Image>,
    pub videos: Vec<Video>,
    pub news: Vec<News>,
}

impl Url {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            last_modification_date: None,
            change_frequency: None,
            priority: None,
            alternates: Vec::new(),
            images: Vec::new(),
            videos: Vec::new(),
            news: Vec::new(),
        }
    }

    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    pub fn set_last_modification_date<T: TimeZone>(mut self, date: DateTime<T>) -> Self {
        self.last_modification_date = Some(date.fixed_offset());
        self
    }

    pub fn set_change_frequency(mut self, frequency: ChangeFrequency) -> Self {
        self.change_frequency = Some(frequency);
        self
    }

    /// Clamp finite priorities to 0..=1, as the PHP package does. Rendering rejects NaN.
    pub fn set_priority(mut self, priority: f64) -> Self {
        self.priority = Some(priority.clamp(0.0, 1.0));
        self
    }

    pub fn add_alternate(mut self, url: impl Into<String>, locale: impl Into<String>) -> Self {
        self.alternates.push(Alternate::new(url, locale));
        self
    }

    pub fn add_image(mut self, image: impl Into<Image>) -> Self {
        self.images.push(image.into());
        self
    }

    pub fn add_video(mut self, video: Video) -> Self {
        self.videos.push(video);
        self
    }

    pub fn add_news(mut self, news: News) -> Self {
        self.news.push(news);
        self
    }

    pub fn path(&self) -> &str {
        path(&self.url)
    }

    pub fn segments(&self) -> Vec<&str> {
        self.path()
            .split('/')
            .filter(|part| !part.is_empty())
            .collect()
    }

    /// Segments are one-based, matching the package API. Zero returns None.
    pub fn segment(&self, index: usize) -> Option<&str> {
        self.segments().get(index.checked_sub(1)?).copied()
    }
}

impl From<&str> for Url {
    fn from(url: &str) -> Self {
        Self::new(url)
    }
}

impl From<String> for Url {
    fn from(url: String) -> Self {
        Self::new(url)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternate {
    pub url: String,
    pub locale: String,
}

impl Alternate {
    pub fn new(url: impl Into<String>, locale: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            locale: locale.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Image {
    pub url: String,
    pub caption: String,
    pub geo_location: String,
    pub title: String,
    pub license: String,
}

impl Image {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Self::default()
        }
    }

    pub fn set_caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    pub fn set_geo_location(mut self, location: impl Into<String>) -> Self {
        self.geo_location = location.into();
        self
    }

    pub fn set_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn set_license(mut self, license: impl Into<String>) -> Self {
        self.license = license.into();
        self
    }
}

impl From<&str> for Image {
    fn from(url: &str) -> Self {
        Self::new(url)
    }
}

impl From<String> for Image {
    fn from(url: String) -> Self {
        Self::new(url)
    }
}

/// At least one location is required; the type prevents creating a location-less video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoLocation {
    Content(String),
    Player(String),
    Both { content: String, player: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    pub thumbnail_loc: String,
    pub title: String,
    pub description: String,
    pub location: VideoLocation,
    pub options: Options,
    pub allow: Options,
    pub deny: Options,
    pub tags: Vec<String>,
}

impl Video {
    pub const OPTION_PLATFORM_WEB: &'static str = "web";
    pub const OPTION_PLATFORM_MOBILE: &'static str = "mobile";
    pub const OPTION_PLATFORM_TV: &'static str = "tv";
    pub const OPTION_YES: &'static str = "yes";
    pub const OPTION_NO: &'static str = "no";

    pub fn new(
        thumbnail: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        location: VideoLocation,
    ) -> Self {
        Self {
            thumbnail_loc: thumbnail.into(),
            title: title.into(),
            description: description.into(),
            location,
            options: Options::new(),
            allow: Options::new(),
            deny: Options::new(),
            tags: Vec::new(),
        }
    }

    pub fn set_options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }
    pub fn set_allow(mut self, allow: Options) -> Self {
        self.allow = allow;
        self
    }
    pub fn set_deny(mut self, deny: Options) -> Self {
        self.deny = deny;
        self
    }
    pub fn set_tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = tags.into_iter().take(32).map(Into::into).collect();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    pub name: String,
    pub language: String,
    pub title: String,
    pub publication_date: DateTime<FixedOffset>,
    pub options: Options,
}

impl News {
    pub const OPTION_ACCESS_SUB: &'static str = "Subscription";
    pub const OPTION_ACCESS_REG: &'static str = "Registration";
    pub const OPTION_GENRES_PR: &'static str = "PressRelease";
    pub const OPTION_GENRES_SATIRE: &'static str = "Satire";
    pub const OPTION_GENRES_BLOG: &'static str = "Blog";
    pub const OPTION_GENRES_OPED: &'static str = "OpEd";
    pub const OPTION_GENRES_OPINION: &'static str = "Opinion";
    pub const OPTION_GENRES_UG: &'static str = "UserGenerated";

    pub fn new<T: TimeZone>(
        name: impl Into<String>,
        language: impl Into<String>,
        title: impl Into<String>,
        date: DateTime<T>,
    ) -> Self {
        Self {
            name: name.into(),
            language: language.into(),
            title: title.into(),
            publication_date: date.fixed_offset(),
            options: Options::new(),
        }
    }

    pub fn set_options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }
}

/// An entry in a sitemap index (not the sitemap document itself).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sitemap {
    pub url: String,
    pub last_modification_date: Option<DateTime<FixedOffset>>,
}

impl Sitemap {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            last_modification_date: Some(Utc::now().fixed_offset()),
        }
    }

    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    pub fn set_last_modification_date<T: TimeZone>(mut self, date: DateTime<T>) -> Self {
        self.last_modification_date = Some(date.fixed_offset());
        self
    }

    pub fn path(&self) -> &str {
        path(&self.url)
    }
}

impl From<&str> for Sitemap {
    fn from(url: &str) -> Self {
        Self::new(url)
    }
}

impl From<String> for Sitemap {
    fn from(url: String) -> Self {
        Self::new(url)
    }
}

fn path(url: &str) -> &str {
    let without_authority = if let Some((_, rest)) = url.split_once("://") {
        rest.find(['/', '?', '#'])
            .map_or("", |index| &rest[index..])
    } else if let Some(rest) = url.strip_prefix("//") {
        rest.find(['/', '?', '#'])
            .map_or("", |index| &rest[index..])
    } else {
        url
    };
    without_authority.split(['?', '#']).next().unwrap_or("")
}
