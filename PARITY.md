# PHP feature parity

These notes compare the API with `spatie/laravel-sitemap` at `815d6dadf2706e04baa7ca11461e8fe4b9d8826e`. XML whitespace and attribute quoting may differ; namespaces, values and document meaning match.

## Feature map

| PHP surface | Rust surface | Coverage |
| --- | --- | --- |
| `Sitemap::create`, `add`, iterable input | `Sitemap::new(base_url)`, `add`, `add_all` | `tests/sitemap.rs` |
| `Sitemapable`, model collections | `Sitemapable::to_sitemap_tag -> Vec<Url>`, `add_sitemapable`, `add_models` | `tests/sitemap.rs` |
| blank input, duplicate URLs, lookup, sorting | first-entry wins, `get_tags`, `get_url`, `has_url`, `sort` | `tests/sitemap.rs` |
| URL lastmod, changefreq, clamped priority including zero | offset-aware Chrono dates, `ChangeFrequency`, `set_priority` | `tests/sitemap.rs` |
| `path`, one-based `segment`, `segments` | same names, `Option<&str>` and `Vec<&str>` | `tests/sitemap.rs` |
| alternate language URLs | `add_alternate`, `Alternate` | `tests/sitemap.rs` |
| images and all optional fields | `add_image`, `Image` | `tests/sitemap.rs` |
| video content/player/both, options, allow/deny, 32 tags | `add_video`, `Video`, `VideoLocation`, option maps | `tests/sitemap.rs` |
| news publication, title, date, options | `add_news`, `News` | `tests/sitemap.rs` |
| index entries, default current lastmod, lookup | `SitemapIndex`, `tags::Sitemap` | `tests/sitemap.rs` |
| XML rendering, XSL processing instructions | `render`, `set_stylesheet`, namespace-aware escaping | `tests/sitemap.rs` |
| file writes, private/public storage | `write_to_file`, `write_to_disk(&mut dyn Disk, path, Visibility)` | `tests/sitemap.rs`, `tests/framework.rs` |
| manual splitting and stylesheet propagation | `max_tags_per_sitemap`, numbered chunks and index | `tests/sitemap.rs` |
| response conversion | contract `IntoResponse`, status 200, `text/xml`, exact XML bytes | `tests/sitemap.rs`, `tests/framework.rs` |
| site crawling, concurrency 10, robots, limits | `SitemapGenerator` over `spatie-crawler` 0.2 | `tests/generator.rs`, `tests/http.rs` |
| pre-crawl filter, post-crawl mutation/filter, response access | `should_crawl`, `has_crawled` with `&Page` | `tests/generator.rs` |
| custom profile and crawler configuration | `crawl_profile` with `CrawlPolicy`, `configure_crawler` with owned builder | `tests/generator.rs` |
| generator splitting, grouped output, optional index | `max_tags_per_sitemap`, `write_grouped_to_file`, `sitemap_index_path`, `public_directory` | `tests/generator.rs` |
| HTTP options and JavaScript | typed `SitemapConfig`, full transport/renderer access through builder | `tests/framework.rs`, `tests/http.rs` |
| provider/config registration | `SitemapServiceProvider`, `from_runtime`, typed transient bindings | `tests/framework.rs` |
| scheduled generation | application-owned command/executable scheduled by its host | executable guide example |

## Idiomatic API differences

- `new` replaces PHP's `create`. Rust tag builders consume and return the tag. Document methods borrow mutably and return `&mut Self`. Generation consumes its builder and returns an owned sitemap; there is no persistent cross-crawl accumulation.
- Manual documents require an explicit base URL. The base is normalized by the URL parser before use, including host casing and percent-encoding spaces. Relative URL strings append to its application path, matching the PHP URL helper. Absolute HTTP(S) URLs remain unchanged. Standalone generators default to the seed origin; `with_base_url` overrides this. Generators resolved from the provider or created with `from_runtime` use `app.url` for relative entries and index URLs. Storage names are adapter responsibilities; pass a disk rather than a facade name.
- Dynamic unions become `Into<Url>`, iterators, `Option`, and typed structs. A `Sitemapable` returns a vector that can be empty, singleton, or multiple entries. Option maps are ordered by key rather than PHP insertion order. Metadata fields are public and editable before insertion; getters borrow stored entries immutably.
- Duplicate URL metadata always keeps the first entry, as PHP rendering does. Rust drops later duplicates at insertion, so `get_tags` and splitting count unique URLs rather than retaining different objects with the same URL. Index entries retain duplicates, as in PHP.
- `get_sitemap` returns all accepted URLs, including when splitting is configured. PHP returns only its first in-memory chunk. This prevents the rest of a crawl from being lost when retrieving a sitemap for further editing. Generator file writes still produce an index whenever a nonzero maximum is configured; manual writes split only above the limit. Zero disables splitting. Responses render one URL set; splitting is a write operation.
- The default crawl profile compares hosts, excluding subdomains; ports and schemes can differ. A custom crawl profile replaces this rule. `should_crawl` still applies with custom profiles. PHP's callback applies only to profile classes that implement its optional callback setter. `should_crawl` prevents fetching and link discovery; `has_crawled` only changes output and can return `Some(tag)`, `None`, or a vector of tags. Its second argument is the crawler's `Page`, including status, headers, body and metadata.
- `set_maximum_crawl_count` counts attempted pages, including failed requests, not only successful sitemap entries. The seed counts and zero makes no page requests. This follows the Rust crawler's limit and bounds work even on broken sites.
- `write_grouped_to_file` is separate from `write_to_file` instead of a string-or-closure overload. It accepts `Option<PathBuf>`; `None` and empty paths exclude a URL. An explicit public directory replaces `public_path`; output outside it uses the basename for index URLs.
- XML is generated directly, without views or a template engine. There is no dependency on a global container, database model base class, PHP, or Node.
- Model examples format the post URL directly instead of using a named-route helper. A `Models<Post>` repository named `posts` loads all posts with `posts.query(&Query::default())` in place of `Post::all()`. Commands implement `Command::name` and `run` instead of a signature property and `handle`; synchronous commands own a Tokio runtime for crawling. Convert sitemaps to responses with `to_response()`. Register routes and schedule commands with the host application.
- `guzzle_options` becomes typed request/connect timeout settings plus `configure_crawler`. Headers, authentication, proxies, redirects, TLS, cookies, middleware, custom extractors and renderers use the underlying crawler API. A Rust `CrawlPolicy` replaces class-name configuration for profiles.
- `Image` supports caption, geographic location, title and license, including fields no longer recommended by some search engines. Video media URLs are emitted as supplied; use absolute URLs. Up to 32 video tags are emitted. An empty alternate locale omits the language value; `x-default` specifies a language-neutral fallback.
- Manual filesystem chunk indexes use the chunk basename; disk writes retain directories in the disk key. Generator writes use `public_directory` to preserve nested URL paths.

## Deliberate safety changes

- XML 1.0 forbidden characters and unsafe dynamic XML option names return errors rather than emitting invalid markup or injecting elements. Text, attributes, URLs and stylesheet attributes are escaped. Finite priorities are clamped; NaN values error. `VideoLocation` makes a video without either location unrepresentable.
- Files are fully rendered and exact output-path collisions are checked before the first write. Split names also work without a `.xml` suffix instead of repeatedly overwriting one file. Indexes are written after chunks. These are not transactional writes: I/O failure may leave some chunks written, and existing stale chunks are not deleted automatically. Aliases through symlinks or differently spelled paths are not detected. Only trusted application code should choose filesystem paths.
- Storage adapters must honor the requested visibility or fail before writing. The legacy `Disk::put` contract alone cannot promise private output. The in-memory adapter validates relative keys and rejects absolute paths, traversal, backslashes and drive prefixes. It tracks visibility and resets it to private for plain `put`.
- The crawler's private-network protections remain enabled. Local/intranet crawls require `SitemapConfig { allow_private_networks: true, ..Default::default() }`. PHP allows those destinations by default. Never accept arbitrary crawl URLs from untrusted callers without an application policy.
- Native JavaScript rendering is opt-in and inherits the crawler's trusted-network warning. Chromium can access network resources outside the navigation scope. Use isolated networking for untrusted pages; a crawl policy is not a browser sandbox. Browser executable paths are process arguments, never shell expressions. The default retains Chromium's OS sandbox.
- Invalid configuration fails instead of silently using defaults. Scheduler/storage failures abort generation; individual HTTP/transport failures are omitted, as in PHP. Use `configure_crawler` with `on_event` to observe failed pages. The crawler's response-body cap and origin limits remain in effect; override them explicitly if needed.
- The published crawler and included test runtime use `rusqlite` 0.41.1 with bundled `libsqlite3-sys` 0.39.1, fixing RUSTSEC-2026-0459. `cargo audit` is part of the package checks.
- The crawler uses `quick-xml` 0.41, fixing RUSTSEC-2026-0194 and RUSTSEC-2026-0195. Its default rejects elements declaring more than 256 namespace bindings instead of allocating without a bound. The package's own XML writer is independent of that parser.
- Lockfiles select `cookie` 0.18.3 and `url` 2.5.9, fixing RUSTSEC-2026-0594 (repeated private-cookie nonces after process forks) and RUSTSEC-2026-0592 (stack overflow on nested `blob:` URLs).

## Runtime contracts

Integration uses the package-facing contracts included in `framework/`. A disk must implement the object-safe `Disk::put_with_visibility` method and honor `Visibility::{Private, Public}`; the default returns an unsupported error before writing. `Response`/`IntoResponse` carry status, headers and response bytes. The package imports only contracts, while the test runtime is a development dependency.

The included runtime has no HTTP server/router or scheduler. Applications must send the response bytes and schedule commands themselves. It does not publish a configuration file; use `SitemapConfig` or register `SitemapServiceProvider` to read application configuration. Compatibility with other framework releases requires an adapter implementing these contracts.

## Operational limits

The package is in-memory, like the PHP implementation. Count splitting does not enforce the sitemap protocol's uncompressed-byte limit. File count limits are opt-in, as in PHP. Synchronous generation commands should own their Tokio runtime rather than nesting a blocking runtime inside an async request handler.

The native Chromium test is opt-in because it requires a browser and an isolated test network. Run checks from the repository root. Local checks and CI cover both the package and its included framework. The package is unpublished and has `publish = false`.

`cargo audit` still reports informational unmaintained-crate warnings for `chrono` (the offset-aware date API) and transitive `fxhash` (through the crawler's HTML selectors). Neither warning is a reported vulnerability; neither is suppressed. Replacing these libraries is separate from the security dependency updates.
