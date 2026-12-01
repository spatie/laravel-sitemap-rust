//! Sitemap entries and their optional metadata. Fields remain editable before rendering.

use chrono::{DateTime, FixedOffset, TimeZone, Utc};
use std::collections::BTreeMap;

mod news;
mod video;

pub use news::News;
pub use video::{Video, VideoLocation};

/// Extension element names and text values, rendered in sorted name order.
pub type Options = BTreeMap<String, String>;

/// How frequently the content at a URL is expected to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeFrequency {
    /// Content changes on every access.
    Always,
    /// Content changes each hour.
    Hourly,
    /// Content changes each day.
    Daily,
    /// Content changes each week.
    Weekly,
    /// Content changes each month.
    Monthly,
    /// Content changes each year.
    Yearly,
    /// Archived content does not change.
    Never,
}

impl ChangeFrequency {
    /// Return the sitemap protocol's lowercase value.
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

/// A URL entry with optional sitemap metadata and extensions.
#[must_use]
#[derive(Debug, Clone, PartialEq)]
pub struct Url {
    /// Absolute or base-relative URL. Blank entries are ignored when added.
    pub url: String,
    /// Last content modification time; omitted by default.
    pub last_modification_date: Option<DateTime<FixedOffset>>,
    /// Expected content change frequency; omitted by default.
    pub change_frequency: Option<ChangeFrequency>,
    /// Relative importance, clamped to 0..=1 when rendered; omitted by default.
    pub priority: Option<f64>,
    /// Alternative language versions of this page.
    pub alternates: Vec<Alternate>,
    /// Images associated with this page.
    pub images: Vec<Image>,
    /// Videos associated with this page.
    pub videos: Vec<Video>,
    /// News articles associated with this page.
    pub news: Vec<News>,
}

impl Url {
    /// Create a URL entry with no optional metadata.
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

    /// Replace the original URL before adding the entry to a sitemap.
    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Set the content's modification time, retaining its UTC offset.
    pub fn set_last_modification_date<T: TimeZone>(mut self, date: DateTime<T>) -> Self {
        self.last_modification_date = Some(date.fixed_offset());
        self
    }

    /// Set the expected content change frequency.
    pub fn set_change_frequency(mut self, frequency: ChangeFrequency) -> Self {
        self.change_frequency = Some(frequency);
        self
    }

    /// Clamp priorities to 0..=1, including infinities. Rendering rejects NaN.
    pub fn set_priority(mut self, priority: f64) -> Self {
        self.priority = Some(priority.clamp(0.0, 1.0));
        self
    }

    /// Add an alternative language version of this page.
    pub fn add_alternate(mut self, url: impl Into<String>, locale: impl Into<String>) -> Self {
        self.alternates.push(Alternate::new(url, locale));
        self
    }

    /// Add an image, accepting a URL string or a configured image entry.
    pub fn add_image(mut self, image: impl Into<Image>) -> Self {
        self.images.push(image.into());
        self
    }

    /// Add video metadata.
    pub fn add_video(mut self, video: Video) -> Self {
        self.videos.push(video);
        self
    }

    /// Add news publication metadata.
    pub fn add_news(mut self, news: News) -> Self {
        self.news.push(news);
        self
    }

    /// Borrow the path without authority, query, or fragment.
    pub fn path(&self) -> &str {
        path(&self.url)
    }

    /// Return nonempty path segments without decoding percent escapes.
    pub fn segments(&self) -> Vec<&str> {
        self.path()
            .split('/')
            .filter(|part| !part.is_empty())
            .collect()
    }

    /// Segments are one-based, matching the package API. Zero returns None.
    pub fn segment(&self, index: usize) -> Option<&str> {
        self.path()
            .split('/')
            .filter(|part| !part.is_empty())
            .nth(index.checked_sub(1)?)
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

/// An alternative language version of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternate {
    /// Absolute or base-relative URL of the translation.
    pub url: String,
    /// Language code, or `x-default` for a fallback page.
    pub locale: String,
}

impl Alternate {
    /// Create an alternate link with its language code.
    pub fn new(url: impl Into<String>, locale: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            locale: locale.into(),
        }
    }
}

/// An image associated with a page. Empty metadata fields are omitted.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Image {
    /// Absolute or base-relative image URL.
    pub url: String,
    /// Image caption.
    pub caption: String,
    /// Geographic location shown in the image.
    pub geo_location: String,
    /// Image title.
    pub title: String,
    /// URL of the image license.
    pub license: String,
}

impl Image {
    /// Create an image with no optional metadata.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Self::default()
        }
    }

    /// Set the image caption.
    pub fn set_caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    /// Set the geographic location shown in the image.
    pub fn set_geo_location(mut self, location: impl Into<String>) -> Self {
        self.geo_location = location.into();
        self
    }

    /// Set the image title.
    pub fn set_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Set the URL of the image license.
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

/// An entry in a sitemap index (not the sitemap document itself).
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sitemap {
    /// Absolute or base-relative sitemap URL.
    pub url: String,
    /// Last modification time. Defaults to the current time; `None` omits it.
    pub last_modification_date: Option<DateTime<FixedOffset>>,
}

impl Sitemap {
    /// Create an index entry using the application's clock when in a Laravel scope.
    /// Standalone callers use the system clock.
    pub fn new(url: impl Into<String>) -> Self {
        let now = laravel::context::Context::current().map_or_else(Utc::now, |_| {
            DateTime::<Utc>::from(
                std::time::SystemTime::try_from(laravel::now().timestamp())
                    .expect("the application clock fits a 64-bit SystemTime"),
            )
        });
        Self {
            url: url.into(),
            last_modification_date: Some(now.fixed_offset()),
        }
    }

    /// Replace the sitemap URL.
    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Set the sitemap's modification time, retaining its UTC offset.
    pub fn set_last_modification_date<T: TimeZone>(mut self, date: DateTime<T>) -> Self {
        self.last_modification_date = Some(date.fixed_offset());
        self
    }

    /// Borrow the path without authority, query, or fragment.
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
