# Changelog

All notable changes to `spatie-laravel-sitemap` will be documented in this file.

## Unreleased

- Rename the Cargo package to `spatie-laravel-sitemap`, retaining `spatie_sitemap` imports.
- Replace `SitemapServiceProvider` with `service_provider()` backed by package tools.
- Read validated `SITEMAP_*` environment defaults before application overrides.
- Test native storage fakes and custom generator bindings alongside real framework integration.
- Initial development.
