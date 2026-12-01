---
title: Handling errors
weight: 3
---

- Constructors validate base and crawl URLs immediately.
- Rendering validates XML characters, extension option names, and priorities.
- File writes render all documents and check for colliding paths before writing anything.
- Filesystem and storage writes are not atomic. An I/O failure can leave earlier files written. Parent directories must already exist.
- Invalid `SITEMAP_*` environment values stop application startup through Laravel's environment validation.

Match typed input errors instead of parsing their display messages:

```rust
use spatie_sitemap::{Error, InvalidInput, Sitemap};

let error = Sitemap::new("https://example.com?query=1").unwrap_err();

match error {
    Error::Invalid(InvalidInput::BaseUrl) => {
        // Use an application URL without a query or fragment.
    }
    other => return Err(other),
}
# Ok::<(), Error>(())
```

- `InvalidInput` distinguishes invalid base URLs, missing filenames, non-UTF-8 disk paths, output collisions, forbidden XML characters, invalid XML option names, and non-finite priorities.
- Both `Error` and `InvalidInput` are non-exhaustive. Include a fallback arm when matching them.
- `Error::Io`, `Error::Url`, and `Error::Crawl` retain their underlying errors.
- `Error::Generation` reports the diagnostic string from a terminal crawler failure.
- Individual failed HTTP pages are omitted from generated sitemaps. To inspect them, register a crawler event callback with `configure_crawler`.
- Disk methods return `laravel::Result` so rendering and storage errors can propagate through a route or console command with `?`.
