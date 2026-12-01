---
title: Videos
weight: 3
---

- Call `add_video` with a thumbnail, title, description, and content or player location.
- `VideoLocation` requires at least one location.
- See [Google Video Sitemaps](https://developers.google.com/search/docs/crawling-indexing/sitemaps/video-sitemaps) for indexing requirements:

```rust
use spatie_sitemap::{Sitemap, tags::{Url, Video, VideoLocation}};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

Sitemap::new("https://example.com")?
    .add(Url::new("https://example.com")
        .add_video(Video::new(
            "https://example.com/images/thumbnail.jpg",
            "Video title",
            "Video Description",
            VideoLocation::Both {
                content: "https://example.com/videos/source.mp4".into(),
                player: "https://example.com/video/123".into(),
            },
        )))
    .write_to_file(&sitemap_path)?;
# assert!(std::fs::read_to_string(sitemap_path)?.contains("<video:title>Video title</video:title>"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

If you want to pass the optional parameters like `family_friendly`, `live`, `platform`, or `tags`:

```rust
use spatie_sitemap::{Sitemap, tags::{Url, Video, VideoLocation}};
# let output = tempfile::tempdir()?;
# let sitemap_path = output.path().join("sitemap.xml");

let options = [
    ("family_friendly".into(), Video::OPTION_YES.into()),
    ("live".into(), Video::OPTION_NO.into()),
].into();
let allow_options = [("platform".into(), Video::OPTION_PLATFORM_MOBILE.into())].into();
let deny_options = [("restriction".into(), "CA".into())].into();
let tags = ["cooking", "recipes"];

Sitemap::new("https://example.com")?
    .add(Url::new("https://example.com")
        .add_video(Video::new(
            "https://example.com/images/thumbnail.jpg",
            "Video title",
            "Video Description",
            VideoLocation::Both {
                content: "https://example.com/videos/source.mp4".into(),
                player: "https://example.com/video/123".into(),
            },
        )
            .set_options(options)
            .set_allow(allow_options)
            .set_deny(deny_options)
            .set_tags(tags)))
    .write_to_file(&sitemap_path)?;
# let xml = std::fs::read_to_string(sitemap_path)?;
# assert!(xml.contains("relationship=\"allow\">mobile"));
# assert!(xml.contains("<video:tag>cooking</video:tag>"));
# assert!(xml.contains("<video:tag>recipes</video:tag>"));
# Ok::<(), Box<dyn std::error::Error>>(())
```
