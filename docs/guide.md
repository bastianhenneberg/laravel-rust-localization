# Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.7
- No database.

| Feature | Default | What it does |
| --- | --- | --- |
| `inertia` | yes | Adds `inertia::shared`. |
| `minijinja` | yes | Adds `locale` and `dir` to `MiniJinja` views. |

# 1. Install

```sh
cargo add laravel-rust-localization
```

# 2. Register the provider

One line on your application builder:

```rust,no_run
# use laravel_rust_localization::LocalizationExt;
# fn main() {
use laravel::Application;
use laravel_rust_localization::LocalizationExt;

Application::configure()
    .with_localization()
    // ...
# ;
# }
```

# 3. Migrate

Nothing to migrate: translations live in files, not in the database.

# 4. Connect users

Optional. The package picks the locale from the request. If your users choose a language in their profile, implement
`PrefersLocale` for them, and switch the rest of the request to their choice in a middleware of your own:

```rust,no_run
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
# use laravel::prelude::*;
# use laravel::auth::Auth;
# use laravel::http::{Next, middleware};
use laravel_rust_localization::{Locale, PrefersLocale, switch_to_locale_of};

impl PrefersLocale for User {
    fn preferred_locale(&self) -> Option<Locale> {
        self.locale.as_deref()?.parse().ok()
    }
}

#[middleware]
async fn profile_locale(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await? {
        switch_to_locale_of(&user).await?;
    }

    Ok(next.run(request).await)
}
# fn main() {}
```

The choice is matched against the locales the application offers, as the browser's header is: `de-AT` gives `de`, and a
language the application doesn't offer leaves the request in the language it detected. `Content-Language` names the
user's language.

An email or notification to someone else should be in their language, not in the language of whoever's request sent it.
Laravel does that when their `Address` has a language, with `Address::with_locale`. For any other work on someone's
behalf there is `in_locale_of`, which works in a request, a job and a console command alike:

```rust,no_run
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
# impl laravel_rust_localization::PrefersLocale for User {
#     fn preferred_locale(&self) -> Option<laravel_rust_localization::Locale> {
#         self.locale.as_deref()?.parse().ok()
#     }
# }
# async fn announce(text: String) {}
# async fn greet(user: User) {
use laravel::lang;
use laravel_rust_localization::in_locale_of;

in_locale_of(&user, async { announce(lang::get!("Your export is ready.")).await }).await;
# }
# fn main() {}
```

Without a preference, or with one you don't offer, the work runs in the default locale.

To write to several people at once, use `join!` or dispatch a job for each, not `laravel::task::spawn`: Laravel keeps
one language for a whole request, so tasks that run at the same time mix up the language of their texts, also for the
rest of the request. A task that needs texts gets them translated.

# 5. What only your application knows

Your translation files, `lang/<locale>.json`.

# 6. Switch it on

Registering the provider is all. The package has no menu and no feature flag: the files in `lang/` decide which
languages there are, and every request gets one of them.

# Translating

Laravel for Rust translates, and its [documentation](https://github.com/laravel/rust-framework/blob/0.x/docs/localization.md)
says how: the English text is the key, `lang::get!` and `lang::choice!` look it up in `lang/<locale>.json`, and
templates have `__` and `trans_choice`. The two macros and `lang::locale` panic outside the application, such as in a
plain unit test; `locale()` of this package is English there. This package adds what is missing around that:

- **The language of the request**, so all of these speak it. See [Locale detection](#locale-detection).
- **German for Laravel's own messages**: validation errors, a failed login, pagination links, the password reset and
  verification mails. Your own `lang/de.json` wins over them.
- **Numbers as the language writes them**, which `lang::choice!` leaves to you:

```rust,no_run
use laravel::lang;
use laravel_rust_localization::number;

# fn main() {
let notes = 1204;

// "1,204 notes" in English, "1.204 Notizen" in German
let title = lang::choice!(notes, ":count note", ":count notes", count = number(notes));
# }
```

`locale()` is the current language as a `Locale`, with its parts and its writing direction.

# Locale detection

The `DetectLocale` middleware runs for every request. It tries these sources in order, and the first one that names a
**supported** locale wins:

| Source | Example | Notes |
| --- | --- | --- |
| Query parameter | `?lang=de` | For this request alone. Matched like `Accept-Language`, so `?lang=de-AT` finds `de`. |
| Cookie | `locale=de` | The visitor's choice, kept by `remember_locale`. |
| `Accept-Language` | `de-AT,de;q=0.9,en;q=0.8` | The browser's preferences. |

When none match, the default locale is used. The middleware hands the locale to `lang::set_locale`, so jobs the request
dispatches run in it too. The response gets `Content-Language` (unless a handler set its own), and
`Vary: Accept-Language` and `Vary: Cookie` for the sources that can decide, so a cache doesn't serve one visitor's
language to another.

## Keeping a visitor's choice

A locale in the query parameter counts for its own request alone: a link from elsewhere can't change a visitor's
language for good. Where a visitor chooses a language, such as in a language menu, `remember_locale` keeps it for their
browser. The middleware answers with the cookie unless the answer is an error (`4xx` or `5xx`); a redirect, a language
menu's usual answer, keeps the choice. It keeps the supported locale the choice matches, such as `de` for `de-AT`, and
nothing for a locale the application doesn't speak:

```rust,no_run
# use laravel::prelude::*;
# #[laravel::input]
# #[validate(anyone)]
# struct ChosenLanguage {
#     #[validate(required)]
#     locale: String,
# }
use laravel_rust_localization::{Locale, remember_locale};

async fn update(Valid(chosen): Valid<ChosenLanguage>) -> laravel::Result<Redirect> {
    if let Ok(locale) = Locale::parse(&chosen.locale) {
        remember_locale(&locale);
    }

    Ok(Redirect::back())
}
# fn main() {}
```

Don't set the `locale` cookie yourself: the `web` group encrypts every cookie a handler sets, and the middleware, which
runs before the group decrypts them, would no longer read it. So the middleware sets it, outside the group.

To go back to the browser's language, such as from an entry "Browser language" in the menu, call `forget_locale()`
instead: the middleware removes the cookie, on the same path it set it, again unless the answer is an error. When a
request calls both, the last call counts.

## Which locales are supported

The locales that have a file in your `lang` directory, such as `lang/de.json`, plus the default locale, `APP_LOCALE`,
which needs none. A file with no texts, `{}`, does count. To offer fewer, list them:

```env
APP_LOCALES=en,de
```

Every locale in the list needs a file, except English, the language of the texts in your code, and the list has to
include the default. Otherwise the application refuses to start and says what is wrong:

```text
APP_LOCALES lists `fr`, but there is no `lang/fr.json`
APP_LOCALE=de is missing from APP_LOCALES=en
```

An application whose default isn't English offers English once it lists it, or, without a list, once it has texts for it,
in `lang/en.json` or in [groups](#moving-from-groups) in `lang/en/`.

With a single locale there is nothing to choose. Every request gets it, whatever the query, the cookie or the browser
say, the response doesn't vary by them, and the Inertia prop `localeSwitcher` is `false`, so pages hide their language
switcher.

## The fallback

A text without a translation stays English, because its English is its key. So leave `APP_FALLBACK_LOCALE` out: its
default is `en`. With `de`, an English visitor would get the German of every text that `lang/en.json` doesn't word
otherwise, and an application that offers English refuses to start:

```text
with APP_FALLBACK_LOCALE=de, English visitors would read that language: remove the setting, and a text without a translation stays English
```

An application that doesn't offer English may fall back to a language of its own.

Before the fallback, a text is looked up in the broader languages its readers share a script with, on the server and in
the pages alike: `de-AT` reads `lang/de.json`, `pt-AO` first `lang/pt-PT.json`, then `lang/pt.json`. `zh-TW` and `zh-HK`
read `lang/zh-Hant.json` and never `lang/zh.json`, which is Simplified Chinese.

## Matching `Accept-Language`

`negotiate` is available on its own:

```rust
use laravel_rust_localization::{Locale, negotiate};

let supported: Vec<Locale> = ["en", "de", "zh-Hans", "zh-Hant"]
    .iter()
    .map(|tag| tag.parse())
    .collect::<Result<_, _>>()?;
let pick = |header| negotiate(header, &supported).map(|locale| locale.tag());

assert_eq!(pick("de-AT,de;q=0.9,en;q=0.8").as_deref(), Some("de"));
assert_eq!(pick("zh-TW").as_deref(), Some("zh-Hant")); // Traditional, never Simplified
assert_eq!(pick("fr,ja").as_deref(), None);
# Ok::<(), laravel_rust_localization::LocalizationError>(())
```

Entries are tried by quality, then in the order the browser sent them. The same locale wins, then the same language and
writing system with the closest region. `q=0` rules a locale out, `*` ends the search, malformed entries are skipped,
and a hostile header is cut off at a sane length.

# Views

With the `minijinja` feature, the provider adds `locale` and `dir` to your templates, beside Laravel's own `__` and
`trans_choice`:

```jinja
<html lang="{{ locale() }}" dir="{{ dir() }}">
```

`dir()` is `rtl` for Arabic, Hebrew, Persian and similar, and `ltr` otherwise.

# Inertia

Share the locale and your translations with every Inertia page from your `HandleInertiaRequests` middleware:

```rust,no_run
# #[cfg(feature = "inertia")]
# mod example {
# use laravel::prelude::*;
# struct HandleInertiaRequests;
use laravel::inertia::{self, Props};

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        laravel_rust_localization::inertia::shared().await
    }
}
# }
# fn main() {}
```

The props are `locale`, `fallbackLocale`, `dir`, `locales`, `localeSwitcher` (whether there is more than one locale to
choose) and `translations`: the texts of your own `lang` directory in the page's language, by their English text. So a
page translates as the server does, and shows the English text where there is no translation:

```ts
const t = (text: string) => (translations[text] as string | undefined) ?? text;

t('Save');
```

The texts packages bring for the server aren't among them. **Every text in your `lang` directory reaches the browser**,
so keep out of it what a visitor must not read.

## Translations once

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

```rust,no_run
# use laravel::Application;
# use laravel_rust_localization::LocalizationExt;
# fn main() {
Application::configure()
    .with_localization_config(|localization| localization.translations_once = false)
# ;
# }
```

## Plural texts in the browser

A text that depends on a number comes whole, by its English plural, as
`{":count roles": {"one": ":count Rolle", "other": ":count Rollen"}}`. One that comes from another language names it
under `@locale`, so it is chosen by that language's rules.
[`js/choose.ts`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/choose.ts) chooses its form
with the browser's `Intl.PluralRules`, which names the same forms as Laravel; copy it next to the function that fills
your placeholders:

```ts
import { choose, type Message, written } from '@/lib/choose';

const english = { '@locale': 'en', one: ':count role', other: ':count roles' };
const message: Message = translations[':count roles'] ?? english;
const text = choose(message, roles.length, locale).replaceAll(':count', written(roles.length, message, locale));
```

`written` writes the number as `number` does on the server. The package's tests check the browser and the server
against the same list of numbers in English, German, French, Polish, Russian, Arabic and Japanese.

# Moving from groups

Before 0.9 this package had translations of its own, by keys such as `messages.welcome`, in groups:
`lang/<locale>/<group>.json`. It still reads them, so an application can move its texts step by step, and says at every
start how many are left. **Version 1.0 stops reading them.**

A group's texts are handed to Laravel under their old keys, so `lang::get!("messages.welcome")` finds
`{"welcome": "…"}` in `lang/de/messages.json`, nested groups with more dots, and the pages get them as
`translations["messages.welcome"]`. A text in `lang/<locale>.json` wins over the same key of a group.

To move, run
[`js/flatten-lang.mjs`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/flatten-lang.mjs)
in your project:

```sh
node flatten-lang.mjs lang
```

It writes `lang/<locale>.json` by the English text of each key, and `lang-keys.json`, which says for each old key what
replaces it in the code. The groups stay until you delete them. Two keys with the same English text and different
translations can't share it: the second one keeps its old key, for you to word differently.

A **text set**, `lang/<locale>/<set>/<group>.json`, is read once the application names it with
`localization.include("notes")`. In Laravel's form it is a directory of its own, `lang/notes/<locale>.json`, which the
module's service provider registers with `app.translations(laravel::embed!("lang/notes"))`.

# Configuration

`with_localization()` reads the environment. To change anything else, use `with_localization_config` instead of it:

```rust,no_run
# use laravel::Application;
# fn main() {
use laravel_rust_localization::{LocalizationExt, Source};

Application::configure()
    .with_localization_config(|localization| {
        localization.sources = vec![Source::Cookie, Source::AcceptLanguage]; // no ?lang=
    })
# ;
# }
```

| Field | Variable | Default | Description |
| --- | --- | --- | --- |
| `supported` | `APP_LOCALES` (`en,de,pt-BR`) | locales with a file | Narrows the locales down, most preferred first. |
| `sources` | none | query, cookie, header | Where to look for a request's locale, in order. |
| `query_parameter` | none | `lang` | The query parameter that names a locale. |
| `cookie` | none | `locale` | The cookie that keeps the locale `remember_locale` chose. |
| `translations_once` | none | `true` | Send Inertia pages the [translations once](#translations-once) for each locale and version of the texts. |
| `sets` | none | none | The text sets to load with the [groups](#moving-from-groups); add one with `include`. |

The default locale and the fallback are Laravel's own settings, `APP_LOCALE` and `APP_FALLBACK_LOCALE`. A value that
isn't a locale, such as `APP_LOCALE=nope!`, a [fallback](#the-fallback) other than English where English is offered, or
a translation file that can't be read **stops the application at startup** with a message that names the problem.

# Errors

Translating never fails: a text without a translation stays English. Errors come from the edges, as a
`LocalizationError`, which implements `std::error::Error`:

| Variant | When |
| --- | --- |
| `InvalidLocale` | text that isn't a locale such as `en` or `pt-BR` |
| `Io` | a translation file or directory can't be read |
| `InvalidFile` | a translation file isn't a JSON object, or a group has a value that isn't text or a group of texts |

# Limitations

- **No date or currency formatting.**
- **No translated routes.** The locale comes from the query, a cookie or the browser, never from the URL path.
- **Laravel's messages in German only.** For another language, `laravel lang:publish fr` lists them for you to
  translate.
