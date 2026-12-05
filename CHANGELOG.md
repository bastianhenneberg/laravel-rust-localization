# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/).

## Unreleased

Breaking: see [UPGRADE.md](UPGRADE.md) for what an application changes.

### Changed

- `LocalizationConfig` is a configuration section of the framework (`#[derive(Section)]`), read by the
  provider with `config.discover`. Its defaults and `from_env` come from the derive, and its fields say which
  variable they read.

### Removed

- `LocalizationConfig::problems`, deprecated in 0.1.1: the framework reports a variable that isn't a locale.

## 0.1.1 – 2026-12-05

### Added

- A test that makes the framework write every validation message it can and checks that each is recognised, so
  a framework release that rewords one fails here instead of leaving it untranslated in an application.
- `ValidationTranslator::summary`, the `message` of a JSON response in a locale.
- `key!`, behind the new `macros` feature: a translation key checked against the application's language files
  at build time, so a misspelled key or a text only one language has stops the build. It lives in the new crate
  `laravel-rust-localization-macros`, since a procedural macro needs a crate of its own; it is released with this
  one under the same version, and the feature brings it along.
- `PrefersLocale` and `in_locale_of`, to run work such as an email in the language its recipient chose, after
  Laravel's `HasLocalePreference`. The preference is matched like `Accept-Language`, so `de-AT` finds `de`.

### Changed

- Faster: the translations an Inertia page gets are built once for each locale and set of groups, not on every
  request (about 520 µs down to 40 µs for 20 KB of translations). The fallback chains of the locales with
  translations are worked out when the translator is built, so translating takes no lock. The bundled
  validation templates are read once.
- `Scope::with_supported` takes anything that becomes an `Arc<[Locale]>`, such as the `Vec<Locale>` it took
  before, so the middleware no longer copies the list for every request.
- `APP_LOCALE`, `APP_FALLBACK_LOCALE` and `APP_LOCALES` are read as locales through the framework, which
  stops the application at startup with every variable that isn't one, named next to the framework's own.
- Of two validation templates that fit a message equally well, the first by rule name wins, whatever order
  the JSON parser keeps.

### Deprecated

- `LocalizationConfig::problems`: it is always empty, since the framework reports the variables itself.

### Fixed

- Outside a request, such as in a job or a console command, `locale()` and the `locale()` view function are the
  application's default locale (`APP_LOCALE`), not always English.
- The `message` of a JSON validation response is in the visitor's language as a whole. It ended in the
  framework's English, as in `Das Feld name ist erforderlich. (and 1 more error)`, and stayed English when no
  error was recognised. Its wording is under `validation.summary` in English and German.

## 0.1.0 – 2026-12-04

First release, as a copy of [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization)
0.1.0 by Moiz Haider (MIT).

### Changed

- Runs on `laravel-rust` 0.2.
- `Catalog::bundled` and `TranslatorBuilder::bundled` return a `Result` instead of panicking.
- The bundled validation messages are English and German.
- Locale detection uses the query parameter, the cookie and `Accept-Language`.
- With a single supported locale nothing is detected, and the Inertia prop `localeSwitcher` tells pages to hide their switcher.
- `APP_LOCALES` only narrows the locales with translations down: a listed locale without translations, or a list without `APP_LOCALE`, stops the application at startup.

### Removed

- Plural messages: `Translator::choice`, `trans_choice`, `tc!`, `Count`, `Translator::plural_category`,
  and the `tc` view function. Objects in translation files are always groups.
- Number formatting: `Translator::number` and the `number` view filter.
- Translated routes: `LocalizedRoutes`, `redirect_to_locale` and `Source::Prefix`.
- The `t!` macro; use `trans` and `trans_with`.
- The validation messages of `laravel-money`, and the Spanish and French translations.
- The dependencies `icu_plurals`, `icu_decimal`, `icu_provider` and `fixed_decimal`.
