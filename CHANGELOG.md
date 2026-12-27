# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/).

## 0.11.0 – 2026-12-27

The package runs on `laravel-rust` 0.7.

### Added

- German for the four messages laravel-rust 0.6 and 0.7 added: a wrong password, a wrong two-factor code, an expired
  login, and too many attempts.

### Fixed

- The pages read a text from the same languages as the server. The framework looks a text up by Unicode's parent
  locales since 0.6, and the pages still cut the parts off a locale: `zh-TW` read Simplified Chinese from `lang/zh.json`
  on a page and `lang/zh-Hant.json` in what the server said, and `pt-AO` left out `lang/pt-PT.json`.

### Changed

- Invalid settings stop the application with a plain error, no longer with one that carries an HTTP status. The message
  is the same.

### Documentation

- UPGRADE and the guide say when English counts as offered: texts in groups in `lang/en/` and a regional English such as
  `en-GB` do too.
- The guide says that `lang::get!` panics outside the application, and in which languages a text is looked up.

### Upgrading

This release requires laravel-rust 0.7: upgrade the application first, as its `docs/upgrade.md` describes, and raise this
dependency to `0.11` in the same step. An application with visitors from Taiwan or Hong Kong needs a
`lang/zh-Hant.json`; [UPGRADE.md](UPGRADE.md) has the details.

The package has no tables, no routes and no `:ui` command, so no table and no route parameter gets another name, and
`laravel wayfinder:generate` changes nothing for it.

## 0.10.0 – 2026-12-26

### Upgrading

Remove `APP_FALLBACK_LOCALE` from the environment: its default, `en`, is the only value that works where English is
offered. An application that sets another there no longer starts, and says so. [UPGRADE.md](UPGRADE.md) shows which
settings are refused.

### Changed

- An application that offers English refuses to start when `APP_FALLBACK_LOCALE` names another language. The key of a
  text is its English, so with `de` an English visitor read German wherever `lang/en.json` doesn't word a text itself,
  on pages and in what the server says. An application that doesn't offer English may still fall back to its own
  language.
- An `APP_FALLBACK_LOCALE` that isn't a locale stops the application without the `inertia` feature too.

## 0.9.0 – 2026-12-24

Laravel for Rust translates now, and this package decides into which language: everything `laravel::lang` does itself is
gone from here.

### Upgrading

The files of an application stay where they are and keep their keys; the calls change. In short: `trans("app.title")`
becomes `lang::get!("app.title")`, `t` in a template `__`, `inertia::shared(&["app"])` becomes
`inertia::shared().await?`, and a page reads `translations["app.title"]` instead of `translations.app.title`.
[UPGRADE.md](UPGRADE.md) has every step. The package has no pages of its own, so there is no `ui` command to run; run
`laravel wayfinder:generate` when the application types its shared props.

### Added

- Laravel's own messages in German, all of them: validation errors, a failed login, pagination links, the password reset
  and verification mails. The application's `lang/de.json` wins over them.
- `switch_to_locale_of(&user)`: the rest of the request in the language someone prefers, if the application offers it.
- `number(n)`: a number as the current language writes it, for `lang::choice!`.
- `Detector::offered` and `Detector::default_locale`.
- `js/flatten-lang.mjs`: moves translation groups into `lang/<locale>.json`, by the English text.

### Changed

- Translation groups, `lang/<locale>/<group>.json`, are handed to `laravel::lang` under their dotted keys. A warning at
  startup says how many texts are left in them; version 1.0 stops reading them.
- `inertia::shared()` is async, takes no groups and shares all texts of the application's `lang` directory as one flat
  map, by their key. Keep out of `lang` what a visitor must not read.
- English needs no file to be listed in `APP_LOCALES`: it is the language of the texts in the code.
- `locale()` is what `laravel::lang::locale()` says, so it follows `lang::set_locale`, and a job runs in the language of
  the request that dispatched it.
- The default and the fallback locale are the framework's `APP_LOCALE` and `APP_FALLBACK_LOCALE`. One that isn't a locale
  stops the application at startup.
- `DetectLocale::new` takes the `Detector` alone, and `Detector::new` the default locale as its second argument.

### Removed

- `trans`, `trans_with`, `trans_choice`, `Translator`, `Catalog`, `Params`, `Count` and the template functions `t` and
  `t_choice`: `laravel::lang` and its `__` and `trans_choice` replace them.
- `ValidationTranslator`, `add_validation_template`, `translate_validation` and `bundled_validation`: the framework
  translates its validation messages.
- `Scope` and `current_locale`: `switch_to_locale_of`, `in_locale_of` and `locale` replace them.
- The settings `default_locale`, `fallback_locale` and `lang_path`, and the variable `LANG_PATH`: the directory is
  `lang`.
- `Locale::parent`, `chain`, `language_only` and `plural_forms`.
- The dependencies `icu_plurals` and `icu_provider`.

### Known limits

- The limit of 0.8.1 counts for all texts now, as Laravel translates them all: several `in_locale_of` of one request that
  run at the same time in tasks of their own (`laravel::task::spawn`) mix up their languages, also in the rest of the
  request. `join!`, one after the other, and a job for each are right.

## 0.8.1 – 2026-12-24

### Fixed

- Laravel's own texts come in the visitor's language. The package now hands the locale it detects to
  `laravel::lang::set_locale`, so `lang::get!`, validation messages the framework translates, the message of a failed
  login and password reset mails no longer stay in `APP_LOCALE`. A language switched to with `Scope::with_locale` counts
  for the framework too, and `in_locale_of` for the work it runs. Jobs dispatched by a request run in its language, as
  the framework does for every request that sets one.

### Known limits

- Laravel keeps one language for a whole request. Where several `in_locale_of` of one request run at the same time in
  tasks of their own (`laravel::task::spawn`), Laravel's own texts can come in the language of another one, also in the
  rest of the request. `join!`, one after the other, and a job for each are right, and so are this package's own texts.

## 0.8.0 – 2026-12-23

The package runs on `laravel-rust` 0.5, which reads `lang/<locale>.json` itself.

### Upgrading

This release requires laravel-rust 0.5. Upgrade the application to laravel-rust 0.5 first, as its `docs/upgrade.md`
describes, and raise this dependency to `0.8` in the same step: an application on laravel-rust 0.5 can't use a package
built for 0.4. If a `lang/<locale>.json` nests a group, such as `{"nav": {"home": "Home"}}`, move the group to
`lang/<locale>/nav.json` as `{"home": "Home"}`: the key stays `nav.home`. See [UPGRADE.md](UPGRADE.md).

### Changed

- A group in `lang/<locale>.json` is refused when the translations are loaded, with the file, the group and the file it
  belongs in named. Laravel for Rust 0.5 reads that file at startup and takes every object in it for plural forms, so
  the application would stop there with an unknown plural form named after the group's first key. Texts and plural
  messages stay allowed in the file; groups in `lang/<locale>/<group>.json` are unchanged.

### Documentation

- The README says what Laravel for Rust's own translations cover, and that this package doesn't set their locale.

## 0.7.1 – 2026-12-18

### Documentation

- The README is short: what the package does, a quick start, what to do when Laravel for Rust ships translations and
  its status, with a note at the top that this is a community package, not made by Laravel. The reference moved to the
  guide on docs.rs (`docs/guide.md`, the crate documentation), whose examples compile as doctests and use `?` instead of
  `unwrap`. UPGRADE.md links to the guide's sections.
- The crate metadata links the documentation and says it is a community package.
- The quick start first names what the package needs, with Laravel for Rust 0.4 and Rust 1.99, and its steps run in
  the order shown.

### Changed

- The examples of `Scope::with_locale` and `Translator::choice` keep to 120 characters a line, like the rest of the
  code.

## 0.7.0 – 2026-12-17

The package runs on `laravel-rust` 0.4, which closes several request and WebSocket memory amplification paths.

### Upgrading

This release requires laravel-rust 0.4. Upgrade the application to laravel-rust 0.4 first and raise this dependency to
`0.7` in the same step: an application on laravel-rust 0.4 can't use a package built for 0.3. The translation files,
the functions and the translated validation messages stay the same. [UPGRADE.md](UPGRADE.md) has the details.

### Changed

- Requires `laravel-rust` 0.4. Its validation messages are the ones 0.3 wrote, so every one of them is still
  recognized and translated.

## 0.6.0 – 2026-12-15

Inertia pages get the translations once by default, `with_locale` keeps to the languages the application offers, and
`forget_locale` takes a visitor back to their browser's language.

### Upgrading

`translations_once` is on by default: let the language menu call `router.flushAll()` after the language changed, or
turn the setting off. `Scope::with_locale` matches the locale against the ones the application offers, and one it
doesn't offer leaves the scope as it is, where before the request ran in it without texts of its own.
[UPGRADE.md](UPGRADE.md) has the details.

### Added

- `forget_locale`: removes the cookie `remember_locale` set, on the path it was set on, so the next request detects the
  locale from the browser again. The last of the two that a request calls counts.

### Changed

- `LocalizationConfig::translations_once` defaults to `true`. A partial reload brings the translations only when it
  asks for `translations`.
- `Scope::with_locale` matches the locale against the supported ones as `negotiate` does: `de-AT` gives `de`, and a
  locale the application doesn't offer switches nothing. A scope started with `Scope::new` alone takes it as it is.

### Documentation

- The README's examples and the remaining ones in the API docs compile as doctests (`no_run`) instead of being
  ignored; `tests/readme.rs` checks that both READMEs show the code that compiles. The profile example no longer calls
  `negotiate` itself.
- The API docs of `with_locale` say which switch names `Content-Language` when several run: the last one to start.

## 0.5.3 – 2026-12-13

### Added

- `Scope::with_locale`: the same scope in another locale, for a middleware that sets the language a user chose in their
  profile. The translator, the supported locales and `translations_once` stay as they were.

### Fixed

- A middleware that sets the language itself no longer loses `translations_once`: the README showed it starting a
  scope with `Scope::new`, which sends every page the translations again. Use `scope.with_locale(locale)` instead.
- `Content-Language` names the locale the application switched to with `Scope::with_locale`, not the detected one.

## 0.5.2 – 2026-12-13

### Added

- `LocalizationConfig::translations_once`: Inertia pages get the translations once for each locale and version of the
  texts, instead of on every visit, where they are most of what a page change sends. Off by default: turn it on once
  the application's language menu calls `router.flushAll()` after the language changed. Without it a page prefetched
  before the change comes in the old language, as it does today, and without any translations when the prefetch is
  answered only after the change. The README has the line, which helps with either setting.

## 0.5.1 – 2026-12-13

### Fixed

- `remember_locale` keeps only a locale the application speaks: the middleware matches the choice against the
  supported locales, as it does the query and the cookie, so `de-AT` keeps `de`, and a locale the application doesn't
  speak keeps no cookie. Before, any locale became a cookie, which the next request ignored.

### Documentation

- When the cookie comes: unless the answer is an error (`4xx` or `5xx`), so a redirect, a language menu's usual
  answer, keeps the choice; and not from a task started with `tokio::spawn`, which leaves the request behind.

## 0.5.0 – 2026-12-13

`?lang=` counts for its own request alone, and a visitor's choice is kept with `remember_locale`.

### Upgrading

`?lang=` no longer sets the cookie: call `remember_locale` where visitors choose a language, and drop
`localization.remember = false`. `LocalizationConfig`, `Detected` and `Source` are `#[non_exhaustive]`: change the
fields of the configuration you are handed instead of writing it as a literal, and give a `match` on `Source` a
wildcard arm. [UPGRADE.md](UPGRADE.md) has the details.

### Added

- `remember_locale`: keeps a locale for the visitor's browser, for the handler of a language menu. The middleware sets
  the cookie, and only after a page that succeeded. Don't set it in the handler: the `web` group would encrypt it, and
  the middleware, which reads it before the group decrypts, would no longer find it.

### Changed

- A locale in the query parameter counts for its own request alone. Before, it set a cookie that lasted, so a link
  from elsewhere changed a visitor's language for good.
- `LocalizationConfig`, `Detected` and `Source` are `#[non_exhaustive]`.

### Removed

- `LocalizationConfig::remember`.

### Documentation

- The README links the upgrade notes, and the code and docs are in US spelling, which `scripts/check-spelling.sh`
  checks in CI.

## 0.4.0 – 2026-12-10

Text sets: the texts of a part of an application that a build may leave out.

### Upgrading

Nothing changes for an application that names no set. Code that builds a `LocalizationConfig` with all its fields
written out adds `sets: Vec::new()`; one that uses `..LocalizationConfig::default()`, as the examples do, needs no
change.

### Added

- Text sets: `lang/<locale>/<set>/<group>.json`, loaded only with `LocalizationConfig::include("<set>")`, under the
  same keys as the groups in `lang/<locale>/`. A set that no locale has, or a name that isn't a plain folder name,
  stops the application at startup.
- `Catalog::add_set`, the same for a catalog of your own.
- `LocalizationConfig::sets`, the sets to load.

## 0.3.0 – 2026-12-09

The package runs on laravel-rust 0.3.

### Upgrading

1. Upgrade the application to laravel-rust 0.3 first, as its `docs/upgrade.md` describes, and raise this dependency
   to `0.3` in the same step: the earlier releases of this package need laravel-rust 0.2.
2. The framework's validation messages read as in 0.2, so their translations stay.
3. `:count` is written as the message's language writes numbers: a test that expects `1000` or `2.5` in German
   expects `1.000` or `2,5` now. In the browser, copy `js/choose.ts` again and fill `:count` with `written`.
4. The `macros` feature and `key!` are gone. Drop `"macros"` from the features of this dependency, and write each
   `key!("messages.welcome")` as the plain `"messages.welcome"`. To keep keys checked in every language, test your
   `lang` files instead: a test that reads each language's keys and fails on one only some languages have, and on
   one no code uses, checks the keys of your pages too, which `key!` never saw.

### Added

- `Count::parse("1.0")`: a count written out, which keeps the digits a float drops, as some languages' plural forms
  read them ("1.0 roles", "1 role" in English).
- `written(count, message, locale)` in `js/choose.ts`: the browser writes `:count` as the server does, checked against
  the same numbers in both.

### Removed

- `key!` and the `macros` feature, with the crate `laravel-rust-localization-macros`, which is not released again. It
  read the language files with a parser of its own, which knew neither the validation messages the package bundles
  nor translations a package adds: `key!("validation.required")` failed the build of a key that translates. No
  application we know used it.

### Changed

- Requires laravel-rust 0.3.
- `:count` is written as the language of the message writes numbers, from CLDR through ICU4X's `icu_decimal`, as the
  browser's `Intl.NumberFormat` does: `1,234.5` in English, `1.234,5` in German, where it was `1234.5` for every
  language. `count` given among the parameters still wins.

### Semver

A minor release: the framework's types are part of the public API, and they are those of laravel-rust 0.3. `key!` and
the `macros` feature are removed; every other function of the package and its signature stay; `:count` reads
differently in languages that group or separate digits otherwise than Rust.

## 0.2.0 – 2026-12-05

Breaking: see [UPGRADE.md](UPGRADE.md) for what an application changes.

### Added

- Plural messages, after the Unicode standard: one text for each CLDR plural form of a language (`one`, `few`,
  `many`, ...) plus texts for exact numbers such as `=0`, written as an object in the translation files. The
  rules come from CLDR through ICU4X (`icu_plurals`), so every language chooses as the browser's
  `Intl.PluralRules` does. Laravel's pipe syntax, whose positions follow its own table of languages, is not
  supported.
- `trans_choice`, `Translator::choice` and the `t_choice` view function choose a plural message's text by a
  number and fill `:count`; `Count` is any integer or floating-point number.
- `Locale::plural_forms`, the forms a plural message must give in a language.
- `js/choose.ts`, the browser's half: chooses an exported plural message's text with `Intl.PluralRules`, by the
  rules of the language a fallback message came from (`@locale` in the export) and with every decimal of the count. The tests check it and the server
  against the same numbers in seven languages.
- `key!` treats a plural message as one key, and lets a regional locale such as `de-AT` fall back to `de`.

### Changed

- A translation file's object of plural forms is one plural message, no longer a group of keys, and is checked
  when it is loaded: a form the language needs but lacks, or one it doesn't use, stops the application with the
  file, key, language and form named.
- The JSON validation summary chooses `validation.summary.more_errors` by its language's plural rules.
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
