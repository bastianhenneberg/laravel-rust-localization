# Laravel Rust Localization

Each folder under `lang/` with translation files is a language your application offers. Visitors get the one their browser asks for, otherwise the default: English, or the language you set in `APP_LOCALE`. Add a folder to offer a language, delete it to take it away; the default always stays.

Translations, locale detection and translated validation messages for [Laravel for Rust](https://laravel.com/rust/docs) applications.

This is a community package. It is not made, maintained or endorsed by Laravel. Deutsch: [README.de.md](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/README.de.md).

**Early release.** This package is young, and its API may still change before 1.0. Versions follow semver: a change that breaks your code comes with a new minor version (0.x), a note in CHANGELOG.md and the steps to take in [UPGRADE.md](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/UPGRADE.md). It is already in use in a real application. Report vulnerabilities privately as described in [SECURITY.md](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/SECURITY.md).

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"en".parse().unwrap(), None, r#"{"greeting": "Hello, :name!"}"#).unwrap();
catalog.add_json(&"de".parse().unwrap(), None, r#"{"greeting": "Hallo, :name!"}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();

let german: Locale = "de-AT".parse().unwrap();
assert_eq!(translator.translate(&german, "greeting", [("name", "Ada")]), "Hallo, Ada!"); // de-AT falls back to de
```

- **A fallback chain.** `de-AT` falls back to `de`, then to any custom fallback, then to the fallback locale. A missing key returns the key, or whatever you decide.
- **Locale detection.** From a query parameter, a cookie, or the `Accept-Language` header, with script-aware matching, so a Taiwanese browser gets Traditional Chinese, not Simplified.
- **Translated validation messages.** The framework's validation errors come out in the visitor's language. English and German are bundled.
- **Views and Inertia.** `t()`, `locale()` and `dir()` in `MiniJinja` templates, and translations shared with Inertia pages.
- **Safe with untrusted input.** Locale tags, `Accept-Language` headers, translation files, and the matching of validation messages are all bounded.

## Origin

This package started as a copy of [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization) 0.1.0 by Moiz Haider, released under the MIT License, whose notice is kept in `LICENSE`. Compared with the original it runs on `laravel-rust` 0.4, leaves out translated routes, and bundles validation messages in English and German only. See `CHANGELOG.md`.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.4
- No database: translations live in files.

| Feature | Default | What it does |
| --- | --- | --- |
| `inertia` | yes | Adds `inertia::shared`. |
| `minijinja` | yes | Adds `t`, `t_choice`, `locale` and `dir` to `MiniJinja` views. |

## 1. Install

```sh
cargo add laravel-rust-localization
```

## 2. Register the provider

One line on your application builder:

```rust
use laravel::Application;
use laravel_rust_localization::LocalizationExt;

Application::configure()
    .with_localization()
    // ...
```

## 3. Migrate

Nothing to migrate: translations live in files, not in the database.

## 4. Connect users

Optional. The package picks the locale from the request. If your users choose a language in their profile, run your own middleware inside the locale middleware and switch the request's scope to their choice:

```rust
use laravel_rust_localization::{Locale, Scope};

#[middleware]
async fn profile_locale(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let (Some(user), Some(scope)) = (auth.user().await?, Scope::current()) else {
        return Ok(next.run(request).await);
    };
    let Some(chosen) = user.locale.as_deref().and_then(|tag| Locale::parse(tag).ok()) else {
        return Ok(next.run(request).await);
    };

    Ok(scope.with_locale(chosen).run(next.run(request)).await)
}
```

`with_locale` matches the choice against the locales the application offers, as the browser's header is matched: `de-AT` gives `de`, and a language the application doesn't offer leaves the request in the language it detected. It keeps the rest of the scope, so `translations_once` still holds and `Content-Language` names the user's language; where several middlewares switch, the last one wins. A scope started with `Scope::new` knows neither the supported locales nor `translations_once`.

An email to someone else should be in their language, not in the language of whoever's request sent it. Implement `PrefersLocale` for your user and send with `in_locale_of`, which works in a request, a job and a console command alike:

```rust
use laravel_rust_localization::{Locale, PrefersLocale, in_locale_of};

impl PrefersLocale for User {
    fn preferred_locale(&self) -> Option<Locale> {
        self.locale.as_deref()?.parse().ok()
    }
}

in_locale_of(&user, mail::to(&user.email).send(ResetPassword { url })).await?;
```

A preference is matched against the locales you offer as `Accept-Language` is, so `de-AT` finds `de`; without one, or with one you don't offer, the default locale is used.

## 5. What only your application knows

Your translation files under `lang/`, and the English messages of your own validation rules (see [Your own rules](#your-own-rules)).

## 6. Switch it on

Registering the provider is all. The package has no menu and no feature flag: the folders under `lang/` decide which languages there are, and every request gets one of them.

## Translation files

```text
lang/
  en.json                 {"Welcome": "Welcome", "nav": {"home": "Home"}}    keys: Welcome, nav.home
  en/
    messages.json         {"greeting": "Hello, :name!"}                       key:  messages.greeting
    validation.json       {"attributes": {"email": "email address"}}          key:  validation.attributes.email
  de.json
  de/messages.json
```

- **`lang/<locale>.json`** holds keys as they are. Nested objects become dotted keys, so `{"nav": {"home": "Home"}}` is `nav.home`. A key can also be a whole sentence: `{"Welcome to our site": "Willkommen auf unserer Seite"}`.
- **`lang/<locale>/<group>.json`** is a group: its keys get the group's name as a prefix, as `lang/en/messages.json` does for `messages.`.
- A locale may be written `pt-BR` or `pt_BR`. A folder or file that isn't a locale is skipped, and a missing `lang` directory is fine.
- A folder is a locale only when it holds a translation file. An empty folder, one with only other files, and a hidden folder such as `.git` are not. A file with no keys, `{}`, does count.
- A file that isn't valid JSON, or has a value that isn't text or a group of texts, stops the application at startup with the file and the key named.

The directory is `lang` in your project, or `LANG_PATH`.

### Text sets

A part of your application that a build may leave out, such as a module behind a Cargo feature, keeps its texts in a **set**: a folder inside each locale, `lang/<locale>/<set>/<group>.json`. A set is loaded only when the application includes it, and then its keys are the same as a group's directly in `lang/<locale>/`: `lang/en/notes/app.json` adds to `app.`, so a set can add to any group.

```text
lang/
  en/
    app.json              {"title": "My app"}          key: app.title
    notes/
      app.json            {"notes": {"title": "Notes"}} key: app.notes.title, only with the set `notes`
```

```rust
Application::configure()
    .with_localization_config(|localization| {
        #[cfg(feature = "notes")]
        localization.include("notes");
    })
```

A build without the feature has none of the set's texts, so a test of your translations sees no text that only the left-out part uses. A set's text replaces the same key of the files loaded before it. A set that no locale has, such as a misspelled one, or a name that isn't a plain folder name, stops the application at startup. A set that only some locales have is no problem at startup: in the others its keys are missing like any other, so they show the fallback locale's text, or the bare key where that lacks it too. A locale counts as offered once it has texts, a set's included: a folder `lang/fr/` with only `lang/fr/notes/` makes French a language to choose as soon as `notes` is included, with little else translated.

### Placeholders

A placeholder is a colon and a name. For a value named `name`:

| Written | Becomes |
| --- | --- |
| `:name` | the value as given: `ada lovelace` |
| `:Name` | the first letter capitalized: `Ada lovelace` |
| `:NAME` | in capitals: `ADA LOVELACE` |

A placeholder with no value stays as written, so `Time: 10:30` is untouched. The template is read once, so a value that happens to contain `:something` is never expanded again.

### Plural messages

A text that depends on a number gives one text for each plural form of its language, under the names CLDR uses, and may add texts for exact numbers:

```json
{
    "roles": {"=0": "No roles", "one": ":count role", "other": ":count roles"}
}
```

```json
{
    "roles": {"one": ":count rola", "few": ":count role", "many": ":count ról", "other": ":count roli"}
}
```

Each language gives exactly the forms it uses: English and German `one` and `other`, French `one`, `many` and `other`, Polish `one`, `few`, `many` and `other`, Arabic all six (`zero`, `one`, `two`, `few`, `many`, `other`), Japanese only `other`. `Locale::plural_forms` lists them. A missing form, or one the language doesn't use, stops the application at startup, and the message names the file, the key, the language and the form:

```text
invalid translation file lang/pl/app.json: `app.roles` in pl lacks the plural form `few`, `many` (pl uses one, few, many, other)
```

The rules are CLDR's, built into `icu_plurals`. When an update of it brings a newer CLDR that gives a language another form, the application names the missing form at startup; your tests load the translations too, so this shows up there first.

An object is a plural message when all its names are plural forms or exact numbers (`=0`, `=12`) and all its values are texts; any other object is a group of keys. A plain text works too: it is the same for every number, as in a language without plural forms.

Laravel writes plurals as `"{0} No roles|{1} :count role|[2,*] :count roles"`, a list whose positions follow Laravel's own table of languages. This package follows the Unicode standard instead, as ICU `MessageFormat` and the browser's `Intl.PluralRules` do: the forms have names, the rules come from CLDR through ICU4X, and the server and the browser choose the same form for the same number.

### Fallbacks

For `de-AT`, a key is looked up in `de-AT`, then `de`, then any custom fallback you set with `TranslatorBuilder::fallback`, then the fallback locale (`en`) and its parents. The first locale with the key wins.

### Missing keys

A key with no translation anywhere in the chain is returned as it is, so a page never breaks. To find them, give the translator a handler:

```rust
use laravel_rust_localization::Translator;

let translator = Translator::builder()
    .on_missing(|locale, key| Some(format!("[{locale}] {key}")))
    .build();

assert_eq!(translator.translate(&"en".parse().unwrap(), "no.such.key", ()), "[en] no.such.key");
```

## Translating

Inside a request, `trans`, `trans_with` and `locale` use the visitor's locale:

```rust
use laravel_rust_localization::{trans, trans_with};

let title = trans("messages.welcome");
let greeting = trans_with("messages.greeting", [("name", user.name.as_str())]);
```

Anywhere else, such as a queued job or a console command, there is no visitor: `locale()` is your default locale (`APP_LOCALE`), and `trans` returns the key. Use a `Translator` and pass the locale:

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"en".parse().unwrap(), Some("mail"), r#"{"subject": "Your receipt, :name"}"#).unwrap();
catalog.add_json(&"de".parse().unwrap(), Some("mail"), r#"{"subject": "Ihre Quittung, :name"}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();

let customer_locale: Locale = "de-CH".parse().unwrap();
assert_eq!(translator.translate(&customer_locale, "mail.subject", [("name", "Ada")]), "Ihre Quittung, Ada");
```

The `Translator` is a service, so code can ask for it with `laravel::resolve::<Translator>()`. It is cheap to clone and safe to share between threads.

### Choosing by a number

`trans_choice` and `Translator::choice` choose a plural message's text by a number, as Laravel's `trans_choice`, and fill `:count` with it:

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"de".parse().unwrap(), None, r#"{"roles": {"=0": "Keine Rollen", "one": ":count Rolle", "other": ":count Rollen"}}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();
let de: Locale = "de".parse().unwrap();

assert_eq!(translator.choice(&de, "roles", 0, ()), "Keine Rollen");
assert_eq!(translator.choice(&de, "roles", 1, ()), "1 Rolle");
assert_eq!(translator.choice(&de, "roles", 2.5, ()), "2,5 Rollen");
```

The number may be any integer or floating-point number, or one written out with `Count::parse("1.0")`, which keeps the digits a float drops: in English `1.0` is "1.0 roles", `1` "1 role". `:count` is the number as the message's language writes it, from CLDR as the browser's `Intl.NumberFormat`: `1,234.5` in English, `1.234,5` in German. Give `count` among the parameters to write it yourself. An exact form such as `=0` wins over the plural forms. A message found through a fallback is chosen by the rules of the language it is written in. `trans` and `translate` give a plural message's `other` form.

## Locale detection

The `DetectLocale` middleware runs for every request. It tries these sources in order, and the first one that names a **supported** locale wins:

| Source | Example | Notes |
| --- | --- | --- |
| Query parameter | `?lang=de` | For this request alone. Matched like `Accept-Language`, so `?lang=de-AT` finds `de`. |
| Cookie | `locale=de` | The visitor's choice, kept by `remember_locale`. |
| `Accept-Language` | `de-AT,de;q=0.9,en;q=0.8` | The browser's preferences. |

When none match, the default locale is used. The response gets `Content-Language` (unless a handler set its own), and `Vary: Accept-Language` and `Vary: Cookie` for the sources that can decide, so a cache doesn't serve one visitor's language to another.

### Keeping a visitor's choice

A locale in the query parameter counts for its own request alone: a link from elsewhere can't change a visitor's language for good. Where a visitor chooses a language, such as in a language menu, `remember_locale` keeps it for their browser. The middleware answers with the cookie unless the answer is an error (`4xx` or `5xx`); a redirect, a language menu's usual answer, keeps the choice. It keeps the supported locale the choice matches, such as `de` for `de-AT`, and nothing for a locale the application doesn't speak:

```rust
use laravel_rust_localization::{Locale, remember_locale};

async fn update(Valid(chosen): Valid<ChosenLanguage>) -> laravel::Result<Redirect> {
    if let Ok(locale) = Locale::parse(&chosen.locale) {
        remember_locale(&locale);
    }

    Ok(Redirect::back())
}
```

Don't set the `locale` cookie yourself: the `web` group encrypts every cookie a handler sets, and the middleware, which runs before the group decrypts them, would no longer read it. So the middleware sets it, outside the group.

To go back to the browser's language, such as from an entry "Browser language" in the menu, call `forget_locale()` instead: the middleware removes the cookie, on the same path it set it, again unless the answer is an error. When a request calls both, the last call counts.

### Which locales are supported

The locales that have translations in your `lang` directory, plus the default locale, which stays even without a folder of its own. The bundled validation translations don't add locales. To offer fewer, list them:

```env
APP_LOCALES=en,de
```

The list only narrows the folders down. Every locale in it needs translations of its own, and it has to include the default (`APP_LOCALE`). Otherwise the application refuses to start and says what is wrong:

```text
APP_LOCALES lists `fr`, but `lang/fr` has no translations
APP_LOCALE=de is missing from APP_LOCALES=en
```

With a single locale there is nothing to choose. Every request gets it, whatever the query, the cookie or the browser say, the response doesn't vary by them, and the Inertia prop `localeSwitcher` is `false`, so pages hide their language switcher.

### Matching `Accept-Language`

`negotiate` is available on its own:

```rust
use laravel_rust_localization::{Locale, negotiate};

let supported: Vec<Locale> = ["en", "de", "zh-Hans", "zh-Hant"].iter().map(|tag| tag.parse().unwrap()).collect();
let pick = |header| negotiate(header, &supported).map(|locale| locale.tag());

assert_eq!(pick("de-AT,de;q=0.9,en;q=0.8").as_deref(), Some("de"));
assert_eq!(pick("zh-TW").as_deref(), Some("zh-Hant")); // Traditional, never Simplified
assert_eq!(pick("fr,ja").as_deref(), None);
```

Entries are tried by quality, then in the order the browser sent them. The same locale wins, then the same language and writing system with the closest region. `q=0` rules a locale out, `*` ends the search, malformed entries are skipped, and a hostile header is cut off at a sane length.

### The request scope, and spawned tasks

The middleware keeps the locale in a task-local `Scope`, so concurrent requests never see each other's locale. A task you spawn yourself does not inherit it. Carry it across:

```rust
use laravel_rust_localization::Scope;

let scope = Scope::current();
laravel::task::spawn(async move {
    let work = async { send_receipt().await };
    match scope {
        Some(scope) => scope.run(work).await,
        None => work.await,
    }
});
```

## Validation messages

The framework words its validation errors in English. This package translates them: a visitor who sends `Accept-Language: de` gets

```json
{ "errors": { "email": ["Das Feld E-Mail-Adresse muss eine gültige E-Mail-Adresse sein."] } }
```

A JSON request still gets its `422`, and a browser form still gets its redirect with the errors and input flashed, now in the visitor's language.

English and German are **bundled** for all of the framework's rules. Override any of them in `lang/<locale>/validation.json`:

```json
{
  "required": ":attribute fehlt.",
  "attributes": { "email": "E-Mail-Adresse", "first_name": "Vorname" }
}
```

`attributes` translates the field names that go into `:attribute`, by the field's path (`first_name`, or `address.city`), or by the name as the English message printed it (`first name`).

### How it works, and what it doesn't touch

The framework keeps no rule names once an error is built, so there is nothing to look a translation up by. This package knows the English template of every built-in rule, recognizes which one produced a message, takes the values out of it, and writes it again from the translated template. So:

- **A message your application wrote is left alone.** Only text that matches a known template is translated.
- **The summary line is translated too.** The top-level `message` of a JSON response is the first error and how many follow, as the framework writes it in English: `Das Feld name ist erforderlich. (und 1 weiterer Fehler)`. Its wording is under `validation.summary`, so you can change it per language; `ValidationTranslator::summary` builds it for responses of your own.
- **Rules with the same English text share a translation.** `exists`, `selected`, `one_of` and `not_one_of` all say "The selected :attribute is invalid.", so one translation serves them all. You can override it under any of those names.
- **Other languages** fall back to the English wording for a rule that has no translation.

### Your own rules

Tell the translator the English message of a rule you wrote, then put its translations under `validation.<name>`:

```rust
Application::configure()
    .with_localization_config(|localization| {
        localization.add_validation_template("no_spaces", "The :attribute field must not contain spaces.");
    })
```

```json
// lang/de/validation.json
{ "no_spaces": "Das Feld :attribute darf keine Leerzeichen enthalten." }
```

To turn the whole feature off, set `translate_validation = false`.

## Views

With the `minijinja` feature, the provider adds these to your templates:

```jinja
<html lang="{{ locale() }}" dir="{{ dir() }}">

{{ t("messages.greeting", name=user.name) }}
{{ t_choice("messages.roles", roles|length) }}
```

`t` and `t_choice` take their placeholders as keyword arguments. `dir()` is `rtl` for Arabic, Hebrew, Persian and similar, and `ltr` otherwise. Output is escaped like any other expression. A translation that contains HTML needs `|safe`, but **never apply `|safe` to a `t()` call that has a placeholder filled from user input**: the value goes in unescaped.

## Inertia

Share the locale and the translations a page needs with every Inertia page from your `HandleInertiaRequests` middleware, which runs inside the locale middleware:

```rust
use laravel::inertia::{self, Props};

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(laravel_rust_localization::inertia::shared(&["messages", "nav"]))
    }
}
```

The props are `locale`, `fallbackLocale`, `dir`, `locales`, `localeSwitcher` (whether there is more than one locale to choose) and `translations`. Name the groups you need, rather than sending every translation to every page.

### Translations once

The translations are most of what a page change sends. So by default, with `translations_once`, a page change sends
them only when the client doesn't have them yet: on the first visit, in another language, or after the texts changed
with a deploy. The client keeps them under a key such as `translations.de.<version>`, the version a hash of the texts,
and the page reads `translations` as before. A partial reload brings them only when it asks for `translations`.

Let your language menu flush Inertia's prefetch cache once the language changed:

```tsx
<Form action={updateLocale()} onSuccess={() => router.flushAll()}>
```

Without the flush, a page prefetched before the change comes from the cache in the old language, and it can come
without any texts: when the prefetch is answered only after the language changed, the page no longer has the old
language's texts to fill in. A language menu that can't flush turns the setting off, and every visit carries the
translations again:

```rust
Application::configure()
    .with_localization_config(|localization| localization.translations_once = false)
```

### Plural messages in the browser

The exported translations keep a plural message whole, as `{"one": ":count role", "other": ":count roles"}`. One that comes from a fallback language names it under `@locale`, so it is chosen by that language's rules. [`js/choose.ts`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/choose.ts) chooses its text with the browser's `Intl.PluralRules`, which names the same forms; copy it next to the function that fills your placeholders:

```ts
import { choose, type Message, written } from '@/lib/choose';

const message = translations.app.roles as Message;
const text = choose(message, roles.length, locale).replaceAll(':count', written(roles.length, message, locale));
```

`written` writes the number as the server does, in the language of the message; the tests check both against the same numbers.

The package's tests check the browser and the server against the same list of numbers in English, German, French, Polish, Russian, Arabic and Japanese. A test that compares the keys of two languages must treat a plural message as one key: German and Polish give different forms of the same message. `Locale::plural_forms` tells which forms a language needs.

## Without Inertia

Turn the `inertia` feature off. `trans`, the `Translator` and the `MiniJinja` functions work the same, and `Translator::export` gives every translation of a locale as a nested JSON object for a client of your own.

## Configuration

`with_localization()` reads the environment. To change anything else, use `with_localization_config` instead of it:

```rust
use laravel_rust_localization::{LocalizationExt, Source};

Application::configure()
    .with_localization_config(|localization| {
        localization.sources = vec![Source::Cookie, Source::AcceptLanguage]; // no ?lang=
    })
```

| Field | Variable | Default | Description |
| --- | --- | --- | --- |
| `default_locale` | `APP_LOCALE` | `en` | Used when a request names no supported locale. |
| `fallback_locale` | `APP_FALLBACK_LOCALE` | `en` | Tried last when a key is missing. |
| `supported` | `APP_LOCALES` (`en,de,pt-BR`) | locales with files | Narrows the locales down, most preferred first. Each needs files, and the default has to be listed. |
| `lang_path` | `LANG_PATH` | `lang` | The translation directory, relative to the project. |
| `sources` | none | query, cookie, header | Where to look for a request's locale, in order. |
| `query_parameter` | none | `lang` | The query parameter that names a locale. |
| `cookie` | none | `locale` | The cookie that keeps the locale `remember_locale` chose. |
| `bundled_validation` | none | `true` | Load the validation messages that ship with the package. |
| `translate_validation` | none | `true` | Translate the framework's validation messages. |
| `translations_once` | none | `true` | Send Inertia pages the [translations once](#translations-once) for each locale and version of the texts. |
| `sets` | none | none | The [text sets](#text-sets) to load as well; add one with `include`. |

A value in the environment that isn't a locale, such as `APP_LOCALE=nope!`, or a translation file that can't be read, **stops the application at startup** with a message that names the problem, rather than failing on the first request.

## Errors

Translating never fails: a missing key returns the key. Errors come from the edges, as a `LocalizationError`, which implements `std::error::Error`:

| Variant | When |
| --- | --- |
| `InvalidLocale` | text that isn't a locale such as `en` or `pt-BR` |
| `Io` | a translation file or directory can't be read |
| `InvalidFile` | a translation file isn't valid JSON, is too large, or has a value that isn't text or a group of texts |

## Limitations

- **No date or currency formatting.** Only `:count` is written as the language writes numbers; other placeholders take what they are given. Plural messages are cardinal ("3 roles"); ordinals ("3rd") and ranges ("1–3 roles") are not supported.
- **No translated routes.** The locale comes from the query, a cookie or the browser, never from the URL path.
- **Validation translation depends on the framework's wording.** It recognizes the English messages of `laravel-rust` 0.4. A newer framework that rewords a message needs a matching update here. The package's tests make the framework write every message it can and fail when one isn't recognized, so a rewording shows up before a release, not in your application. Only the rules that need a database, a signed-in user or an uploaded file (`unique`, `current_password`, `file`, `image`, `mimes`, `extensions`, `min_kilobytes`, `max_kilobytes`) are compared with their wording alone.

## Developing

```sh
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo test --no-default-features --locked   # the core alone
cargo deny check
scripts/rust-like-ci.sh                      # CI's Rust jobs with the Rust CI pins, in Docker
```

Tests need no database, no `.env` and no server.

## License

MIT. See `LICENSE`.
