# Laravel Rust Localization

Translations, locale detection and translated validation messages for
[Laravel for Rust](https://github.com/laravel/rust-framework) applications.

This is a community package. It is not made, maintained or endorsed by Laravel.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-localization.svg)](https://crates.io/crates/laravel-rust-localization)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-localization)](https://docs.rs/laravel-rust-localization)
[![CI](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-localization.svg)](LICENSE)

[Deutsch](README.de.md)

- **A language per folder.** Each folder under `lang/` with translation files is a language your application offers;
  the default, English or `APP_LOCALE`, always stays.
- **Locale detection.** From `?lang=`, a cookie the visitor's choice set, or `Accept-Language`, with script-aware
  matching, so a Taiwanese browser gets Traditional Chinese, not Simplified.
- **A fallback chain.** `de-AT` falls back to `de`, then to the fallback locale. A missing key returns the key; a
  `Translator` you build yourself can take a handler instead.
- **Plural messages** by the CLDR rules of each language, with `:count` written as the language writes numbers.
- **Translated validation messages.** The framework's validation errors come out in the visitor's language. English
  and German are bundled.
- **Views and Inertia.** `t()`, `locale()` and `dir()` in MiniJinja templates, and translations shared with Inertia
  pages.
- **Bounded with untrusted input.** Locale tags, `Accept-Language` headers and translation files have limits.

No database.

## Quick start

Laravel for Rust 0.4 · Rust 1.99. You need no database: translations live in files.

```sh
cargo add laravel-rust-localization
```

```rust
use laravel::Application;
use laravel_rust_localization::LocalizationExt;

Application::configure()
    .with_localization()
    // ...
```

A German text file, `lang/de/messages.json`:

```json
{ "welcome": "Willkommen", "greeting": "Hallo, :name!" }
```

```rust
use laravel_rust_localization::{trans, trans_with};

let title = trans("messages.welcome");
let greeting = trans_with("messages.greeting", [("name", user.name.as_str())]);
```

Inside a request, `trans` uses the visitor's language. The [guide on docs.rs](https://docs.rs/laravel-rust-localization)
covers translation files, plural messages, detection, validation messages, views, Inertia and the configuration.

## If Laravel for Rust ships translations

Laravel for Rust 0.4 has no translations. A prototype is open as a draft pull request,
[laravel/rust-framework#309 “JSON translations”](https://github.com/laravel/rust-framework/pull/309): one JSON file
per language, keyed by the English text, a locale per request, and validation messages translated through the same
keys. It has no plural messages yet. It may change before it is merged.

Once a release has it, you can move where it covers what you use: flat keys in `lang/<locale>.json`, without nested
objects or plural messages, keep their files while the calls become the framework's, the framework's validation
translation replaces this package's, and groups (`lang/<locale>/<group>.json`) become keys of their own. A version of
this package for that release would list the steps in [UPGRADE.md](UPGRADE.md).

This package started as a copy of [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization)
0.1.0 by Moiz Haider, under the MIT License, whose notice is kept in [LICENSE](LICENSE). It runs on `laravel-rust`
0.4, leaves out translated routes and bundles validation messages in English and German only.

## Status

Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
[CHANGELOG](CHANGELOG.md) with the steps to upgrade. Security fixes go to the latest minor version: report a
vulnerability privately as described in [SECURITY.md](SECURITY.md).

## License

MIT, see [LICENSE](LICENSE).
