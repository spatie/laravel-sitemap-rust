use super::Options;
use chrono::{DateTime, FixedOffset, TimeZone};

/// A news article's publication details.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    /// Publication name.
    pub name: String,
    /// Publication language code.
    pub language: String,
    /// Article title.
    pub title: String,
    /// Article publication time with its original UTC offset.
    pub publication_date: DateTime<FixedOffset>,
    /// Additional news elements.
    pub options: Options,
}

impl News {
    /// Subscription access option value.
    pub const OPTION_ACCESS_SUB: &'static str = "Subscription";
    /// Registration access option value.
    pub const OPTION_ACCESS_REG: &'static str = "Registration";
    /// Press release genre option value.
    pub const OPTION_GENRES_PR: &'static str = "PressRelease";
    /// Satire genre option value.
    pub const OPTION_GENRES_SATIRE: &'static str = "Satire";
    /// Blog genre option value.
    pub const OPTION_GENRES_BLOG: &'static str = "Blog";
    /// Editorial genre option value.
    pub const OPTION_GENRES_OPED: &'static str = "OpEd";
    /// Opinion genre option value.
    pub const OPTION_GENRES_OPINION: &'static str = "Opinion";
    /// User-generated genre option value.
    pub const OPTION_GENRES_UG: &'static str = "UserGenerated";

    /// Create an article with its required publication details.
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

    /// Replace additional news elements. Element names are validated when rendered.
    pub fn set_options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }
}
