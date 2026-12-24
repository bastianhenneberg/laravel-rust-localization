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

Laravel for Rust 0.5 · Rust 1.99. You need no database: translations live in files.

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

## Laravel for Rust's own translations

Laravel for Rust 0.5 brings [translations of its own](https://github.com/laravel/rust-framework/blob/0.x/docs/localization.md):
one `lang/<locale>.json` per language keyed by the English text, `lang::get!` and `lang::choice!` with plural forms,
a locale per request through `lang::set_locale`, and its own messages translated. It reads `lang/<locale>.json` itself
when the application starts, so this package allows only texts and plural messages there; groups belong in
`lang/<locale>/<group>.json`, which the framework leaves alone. The locale this package detects counts for both: it
calls `lang::set_locale`, so `lang::get!` and Laravel's own messages and mails follow the visitor.

This package started as a copy of [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization)
0.1.0 by Moiz Haider, under the MIT License, whose notice is kept in [LICENSE](LICENSE). It runs on `laravel-rust`
0.5, leaves out translated routes and bundles validation messages in English and German only.

## Status

Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
[CHANGELOG](CHANGELOG.md) with the steps to upgrade. Security fixes go to the latest minor version: report a
vulnerability privately as described in [SECURITY.md](SECURITY.md).

## License

MIT, see [LICENSE](LICENSE).
