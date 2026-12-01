# Generate sitemaps with ease

Generate XML sitemaps by crawling a website, adding URLs manually, or combining both. Include images, videos, news articles and language alternates.

```rust
use spatie_sitemap::{Sitemap, tags::Url};

let mut sitemap = Sitemap::new("https://example.com")?;
sitemap
    .add("/")
    .add(Url::new("/about").set_priority(0.8));

let xml = sitemap.render()?;
# assert!(xml.contains("https://example.com/about"));
# Ok::<(), spatie_sitemap::Error>(())
```

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-sitemap-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-sitemap-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-sitemap-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-sitemap
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All Contributors](https://github.com/spatie/laravel-sitemap-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
