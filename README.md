# Laravel Rust Localization

The language of each visitor for [Laravel for Rust](https://github.com/laravel/rust-framework) applications: Laravel
translates, this package decides into which language.

This is a community package. It is not made, maintained or endorsed by Laravel.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-localization.svg)](https://crates.io/crates/laravel-rust-localization)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-localization)](https://docs.rs/laravel-rust-localization)
[![CI](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-localization.svg)](LICENSE)

[Deutsch](README.de.md)

- **Locale detection.** From `?lang=`, a cookie the visitor's choice set, or `Accept-Language`, with script-aware
  matching, so a Taiwanese browser gets Traditional Chinese, not Simplified.
- **A choice that is kept**, for a browser with `remember_locale`, or in a user's profile with `switch_to_locale_of`.
- **Only languages you offer.** Each `lang/<locale>.json` is one; the default, `APP_LOCALE`, always stays.
- **Laravel's own messages in German**: validation errors, a failed login, the password reset and verification mails.
- **Inertia and views.** Your translations, the locale and the text direction for Inertia pages, `locale()` and `dir()`
  for MiniJinja templates, and numbers as each language writes them. Inertia pages get every text in `lang/`, so keep
  out of it what a visitor must not read.
- **Bounded with untrusted input.** Locale tags and `Accept-Language` headers have limits.

No database.

## Quick start

Laravel for Rust 0.5 · Rust 1.99. You need no database.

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

A German text file, `lang/de.json`, by the English text:

```json
{ "Welcome": "Willkommen", "Hello, :name!": "Hallo, :name!" }
```

```rust
use laravel::lang;

let title = lang::get!("Welcome");
let greeting = lang::get!("Hello, :name!", name = user.name);
```

A visitor whose browser asks for German now reads "Willkommen". The
[guide on docs.rs](https://docs.rs/laravel-rust-localization) covers detection, a language in the user's profile,
Inertia, views and the configuration; [Laravel's documentation](https://github.com/laravel/rust-framework/blob/0.x/docs/localization.md)
covers translation files, placeholders and plural texts.

Texts still in groups, `lang/<locale>/<group>.json`, as before 0.9? They keep working until 1.0:
[UPGRADE.md](UPGRADE.md) says how to move them.

This package started as a copy of [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization)
0.1.0 by Moiz Haider, under the MIT License, whose notice is kept in [LICENSE](LICENSE). It runs on `laravel-rust`
0.5, leaves out translated routes, and since 0.9 leaves translating itself to Laravel.

## Status

Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
[CHANGELOG](CHANGELOG.md) with the steps to upgrade. Security fixes go to the latest minor version: report a
vulnerability privately as described in [SECURITY.md](SECURITY.md).

## License

MIT, see [LICENSE](LICENSE).
