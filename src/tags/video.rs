use super::Options;

/// At least one location is required; the type prevents creating a location-less video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoLocation {
    /// Direct URL to the video file.
    Content(String),
    /// URL of an embeddable video player.
    Player(String),
    /// Both a direct file and an embeddable player.
    Both {
        /// Direct URL to the video file.
        content: String,
        /// URL of an embeddable video player.
        player: String,
    },
}

/// Video metadata with a required content or player location.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    /// Absolute thumbnail URL.
    pub thumbnail_loc: String,
    /// Video title.
    pub title: String,
    /// Video description.
    pub description: String,
    /// Direct content URL, player URL, or both.
    pub location: VideoLocation,
    /// Additional video elements.
    pub options: Options,
    /// Elements with `relationship="allow"`.
    pub allow: Options,
    /// Elements with `relationship="deny"`.
    pub deny: Options,
    /// Video keywords; only the first 32 are rendered.
    pub tags: Vec<String>,
}

impl Video {
    /// Web platform option value.
    pub const OPTION_PLATFORM_WEB: &'static str = "web";
    /// Mobile platform option value.
    pub const OPTION_PLATFORM_MOBILE: &'static str = "mobile";
    /// Television platform option value.
    pub const OPTION_PLATFORM_TV: &'static str = "tv";
    /// Affirmative option value.
    pub const OPTION_YES: &'static str = "yes";
    /// Negative option value.
    pub const OPTION_NO: &'static str = "no";

    /// Create a video with its required metadata and location.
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

    /// Replace additional video elements. Element names are validated when rendered.
    pub fn set_options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }

    /// Replace elements with an `allow` relationship.
    pub fn set_allow(mut self, allow: Options) -> Self {
        self.allow = allow;
        self
    }

    /// Replace elements with a `deny` relationship.
    pub fn set_deny(mut self, deny: Options) -> Self {
        self.deny = deny;
        self
    }

    /// Replace keywords, keeping at most 32.
    pub fn set_tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = tags.into_iter().take(32).map(Into::into).collect();
        self
    }
}
