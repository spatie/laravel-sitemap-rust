# Changelog

All notable changes to `spatie-laravel-sitemap` will be documented in this file.

## 0.1.3

- Run framework and model integration tests on Laravel Rust 0.3 with package-tools 0.1.8.
- Select SQLite explicitly when building documentation and verifying the release archive.
- Refresh locked dependencies to remove yanked versions.
- Keep the existing chrono date types. Its unmaintained-crate advisory has no fixed release.

## 0.1.2 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## Unreleased

## 0.1.1 - 2026-12-01

- Use the Laravel application clock for default sitemap-index modification dates, including split writes. Preserve standalone construction and explicit date overrides.
- Cover frozen application time, subsecond precision and explicit timezone offsets.

## 0.1.0

- Replace string validation errors with `Error::Invalid(InvalidInput)`; both error enums are non-exhaustive.
- Document all public APIs and enforce documentation, builder-use, and ownership lints.
- Move video and news tags into focused modules without changing their imports.
- Avoid shared policy ownership and cloning URL metadata during grouped output.
- Discover guide doctests recursively and simplify the README into task-oriented examples and lists.
- Rename the Cargo package to `spatie-laravel-sitemap`, retaining `spatie_sitemap` imports.
- Replace `SitemapServiceProvider` with `service_provider()` backed by package tools.
- Read validated `SITEMAP_*` environment defaults before application overrides.
- Test native storage fakes and custom generator bindings alongside real framework integration.
- Initial development.
