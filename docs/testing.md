---
title: Testing
weight: 99
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets --all-features
cargo test --locked --workspace --doc --all-features
cargo doc --locked --workspace --no-deps --all-features --features laravel/database-sqlite
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

- Run `./scripts/check` for the package checks with Rust and rustdoc warnings denied.
- Clippy checks error documentation, consuming builder results, redundant clones, and needless collections in addition to its default lints.
- Every guide under `docs/` is discovered recursively for doctests. New guide pages need no manual registration.
- Integration tests use `#[laravel::test]`, `storage::fake`, real routes and disks, SQLite models, and live HTTP crawling.
- Provider tests cover environment validation, application overrides, fresh service bindings, and boot validation.

The package has no models, queued jobs or events of its own. Model tests implement `Sitemapable` on an application model; custom crawling behavior uses native container bindings rather than a separate registration system.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --workspace --all-targets --all-features
cargo +1.99.0 test --locked --workspace --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

An audit requires access to the RustSec advisory database. No sibling checkout or external database server is needed for tests.

The Chromium integration test is opt-in. On an isolated trusted network, set `SITEMAP_CHROME` to an installed browser executable and run `cargo test --locked --test http native_javascript -- --ignored`. S3 writes require the application's configured cloud account and are not exercised by the default suite.

CI runs stable checks on Linux, macOS and Windows, and separate MSRV and audit jobs on Linux. Run `cargo package --locked --features laravel/database-sqlite` to verify a registry archive without publishing it. Archive and documentation builds select SQLite explicitly to avoid the framework's driverless database build issue; consumers still choose their own driver.
