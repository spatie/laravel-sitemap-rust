# Changelog

All notable changes to `spatie-laravel-sitemap` will be documented in this file.

## 0.1.4 - Unreleased

- Require Package Tools >=0.1.10, <1.0 and use `SitemapConfig` as the package identity to keep nested package providers distinct. The public return type remains `impl ServiceProvider`.
- Require Laravel Rust >=0.3.0, <1.0 and test 0.3, 0.4 and the latest release.

## 0.1.3 - 2026-12-16

- Allow spatie-crawler 0.3, including its credential-scoping and crawl-budget fixes, while retaining 0.2 for older Laravel SQLite dependencies.
- Test Laravel Rust 0.4 explicitly while retaining the existing minimum framework coverage.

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
