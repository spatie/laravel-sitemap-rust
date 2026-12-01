use crate::{IntoResponse, InvalidInput, Response, Result, tags, xml};
use laravel::storage::Disk;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

/// Models may emit zero, one, or several URL tags, including string conversions.
pub trait Sitemapable {
    /// Return the URL entries represented by this model, or an empty list to omit it.
    fn to_sitemap_tag(&self) -> Vec<tags::Url>;
}

/// An editable collection of URL entries, deduplicated by their original URL.
#[derive(Debug, Clone)]
pub struct Sitemap {
    pub(crate) base_url: String,
    pub(crate) tags: Vec<tags::Url>,
    seen: HashSet<String>,
    pub(crate) maximum_tags: usize,
    pub(crate) stylesheet: Option<String>,
}

impl Sitemap {
    /// Create an empty sitemap with an explicit application URL.
    ///
    /// # Errors
    /// Returns an error if the base URL is not an HTTP(S) URL without credentials,
    /// query, or fragment.
    pub fn new(base_url: impl AsRef<str>) -> Result<Self> {
        Ok(Self {
            base_url: xml::base_url(base_url.as_ref())?,
            tags: Vec::new(),
            seen: HashSet::new(),
            maximum_tags: 0,
            stylesheet: None,
        })
    }

    /// Blank URLs are ignored. The first tag for each URL wins, including its metadata.
    pub fn add(&mut self, tag: impl Into<tags::Url>) -> &mut Self {
        let tag = tag.into();
        if !tag.url.trim().is_empty() && self.seen.insert(tag.url.clone()) {
            self.tags.push(tag);
        }
        self
    }

    /// Add entries in order, ignoring blank and duplicate URLs.
    pub fn add_all(&mut self, tags: impl IntoIterator<Item = impl Into<tags::Url>>) -> &mut Self {
        for tag in tags {
            self.add(tag);
        }
        self
    }

    /// Add all entries emitted by a model.
    pub fn add_sitemapable(&mut self, model: &impl Sitemapable) -> &mut Self {
        self.add_all(model.to_sitemap_tag())
    }

    /// Add entries emitted by each model in iteration order.
    pub fn add_models<'a, M: Sitemapable + 'a>(
        &mut self,
        models: impl IntoIterator<Item = &'a M>,
    ) -> &mut Self {
        for model in models {
            self.add_sitemapable(model);
        }
        self
    }

    /// Borrow the entries in their current output order.
    pub fn get_tags(&self) -> &[tags::Url] {
        &self.tags
    }
    /// Find an entry by its original, unresolved URL.
    pub fn get_url(&self, url: &str) -> Option<&tags::Url> {
        self.tags.iter().find(|tag| tag.url == url)
    }
    /// Check whether an original, unresolved URL has been added.
    pub fn has_url(&self, url: &str) -> bool {
        self.seen.contains(url)
    }
    /// Sort entries lexicographically by their original URLs, case-sensitively.
    pub fn sort(&mut self) -> &mut Self {
        self.tags.sort_by(|left, right| left.url.cmp(&right.url));
        self
    }
    /// Zero disables count-based splitting, matching the default.
    pub fn max_tags_per_sitemap(&mut self, maximum: usize) -> &mut Self {
        self.maximum_tags = maximum;
        self
    }
    /// Attach an XSL stylesheet to the document and any split files.
    pub fn set_stylesheet(&mut self, url: impl Into<String>) -> &mut Self {
        self.stylesheet = Some(url.into());
        self
    }

    /// Rendering and HTTP responses always return a single URL set. Only writes split.
    ///
    /// # Errors
    /// Returns an error for forbidden XML characters, invalid option names, or
    /// non-finite priorities.
    pub fn render(&self) -> Result<String> {
        xml::sitemap(&self.base_url, self.stylesheet.as_deref(), &self.tags)
    }

    /// Write the document, splitting it into numbered files and an index if needed.
    /// Parent directories must already exist. Writes are not atomic.
    ///
    /// # Errors
    /// Returns rendering, output path, or filesystem errors.
    pub fn write_to_file(&self, path: impl AsRef<Path>) -> Result<&Self> {
        let path = path.as_ref();
        let url_path = path
            .file_name()
            .ok_or(InvalidInput::MissingFilename)?
            .to_string_lossy();
        write_files(self.files(path, &url_path, false)?)?;
        Ok(self)
    }

    /// Write using the disk's configured access policy. Laravel has no per-file visibility.
    ///
    /// # Errors
    /// Returns rendering, output path, or storage errors. Writes are not atomic.
    pub async fn write_to_disk(&self, disk: &Disk, path: &str) -> laravel::Result<&Self> {
        for (path, xml) in self.files(Path::new(path), path, false)? {
            disk.put(
                &path
                    .to_str()
                    .ok_or(InvalidInput::NonUtf8DiskPath)?
                    .replace('\\', "/"),
                xml,
            )
            .await?;
        }
        Ok(self)
    }

    /// Render a `text/xml` response without splitting the document.
    ///
    /// # Errors
    /// Returns the same validation errors as [`Self::render`].
    pub fn to_response(&self) -> Result<Response> {
        Ok(response(self.render()?))
    }

    pub(crate) fn files(
        &self,
        path: &Path,
        url_path: &str,
        force_index: bool,
    ) -> Result<Vec<(PathBuf, String)>> {
        if self.maximum_tags == 0 || (!force_index && self.tags.len() <= self.maximum_tags) {
            return Ok(vec![(path.into(), self.render()?)]);
        }
        let mut index = SitemapIndex::new(&self.base_url)?;
        index.stylesheet.clone_from(&self.stylesheet);
        let mut files = Vec::new();
        // A generator with an enabled limit writes an index even for an empty crawl.
        for (number, chunk) in self.tags.chunks(self.maximum_tags).enumerate() {
            let output_path = chunk_path(path, number)?;
            let chunk_url = chunk_path(Path::new(url_path), number)?;
            index.add(chunk_url.to_string_lossy().replace('\\', "/"));
            files.push((
                output_path,
                xml::sitemap(&self.base_url, self.stylesheet.as_deref(), chunk)?,
            ));
        }
        if self.tags.is_empty() && force_index {
            let output_path = chunk_path(path, 0)?;
            index.add(
                chunk_path(Path::new(url_path), 0)?
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
            files.push((output_path, self.render()?));
        }
        files.push((path.into(), index.render()?));
        Ok(files)
    }
}

/// An ordered collection of references to sitemap documents.
#[derive(Debug, Clone)]
pub struct SitemapIndex {
    base_url: String,
    tags: Vec<tags::Sitemap>,
    stylesheet: Option<String>,
}

impl SitemapIndex {
    /// Create an empty index with an explicit application URL.
    ///
    /// # Errors
    /// Returns an error for an invalid base URL, as with [`Sitemap::new`].
    pub fn new(base_url: impl AsRef<str>) -> Result<Self> {
        Ok(Self {
            base_url: xml::base_url(base_url.as_ref())?,
            tags: Vec::new(),
            stylesheet: None,
        })
    }
    /// Append an entry. Unlike URL sets, indexes preserve duplicate entries.
    pub fn add(&mut self, tag: impl Into<tags::Sitemap>) -> &mut Self {
        self.tags.push(tag.into());
        self
    }
    /// Borrow entries in insertion order.
    pub fn get_tags(&self) -> &[tags::Sitemap] {
        &self.tags
    }
    /// Find the first entry with the given original URL.
    pub fn get_sitemap(&self, url: &str) -> Option<&tags::Sitemap> {
        self.tags.iter().find(|tag| tag.url == url)
    }
    /// Check whether an entry has the given original URL.
    pub fn has_sitemap(&self, url: &str) -> bool {
        self.get_sitemap(url).is_some()
    }
    /// Attach an XSL stylesheet to the index.
    pub fn set_stylesheet(&mut self, url: impl Into<String>) -> &mut Self {
        self.stylesheet = Some(url.into());
        self
    }
    /// Render a sitemap index as XML.
    ///
    /// # Errors
    /// Returns an error if any text contains a forbidden XML character.
    pub fn render(&self) -> Result<String> {
        xml::index(&self.base_url, self.stylesheet.as_deref(), &self.tags)
    }
    /// Write the index to an existing parent directory.
    ///
    /// # Errors
    /// Returns rendering or filesystem errors.
    pub fn write_to_file(&self, path: impl AsRef<Path>) -> Result<&Self> {
        std::fs::write(path, self.render()?)?;
        Ok(self)
    }
    /// Write the index using the disk's configured access policy.
    ///
    /// # Errors
    /// Returns rendering or storage errors.
    pub async fn write_to_disk(&self, disk: &Disk, path: &str) -> laravel::Result<&Self> {
        disk.put(path, self.render()?).await?;
        Ok(self)
    }

    /// Render a `text/xml` response.
    ///
    /// # Errors
    /// Returns the same validation errors as [`Self::render`].
    pub fn to_response(&self) -> Result<Response> {
        Ok(response(self.render()?))
    }
}

impl IntoResponse for Sitemap {
    fn into_response(self) -> Response {
        self.to_response()
            .map_err(laravel::Error::from)
            .into_response()
    }
}

impl IntoResponse for SitemapIndex {
    fn into_response(self) -> Response {
        self.to_response()
            .map_err(laravel::Error::from)
            .into_response()
    }
}

fn response(xml: String) -> Response {
    Response::new(xml).with_header("content-type", "text/xml")
}

pub(crate) fn chunk_path(path: &Path, number: usize) -> Result<PathBuf> {
    let stem = path.file_stem().ok_or(InvalidInput::MissingFilename)?;
    let mut name = stem.to_os_string();
    name.push(format!("_{number}"));
    if let Some(extension) = path.extension() {
        name.push(".");
        name.push(extension);
    } else {
        name.push(".xml");
    }
    Ok(path.with_file_name(name))
}

pub(crate) fn write_files(files: Vec<(PathBuf, String)>) -> Result<()> {
    let mut paths = HashSet::new();
    for (path, _) in &files {
        if !paths.insert(path) {
            return Err(InvalidInput::OutputCollision(path.clone()).into());
        }
    }
    for (path, xml) in files {
        std::fs::write(path, xml)?;
    }
    Ok(())
}
