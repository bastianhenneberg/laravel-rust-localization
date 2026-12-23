# Upgrading

Deutsch: [UPGRADE.de.md](UPGRADE.de.md).

## From 0.7 to 0.8

Upgrade the application to laravel-rust 0.5 first, as its `docs/upgrade.md` describes, and raise this dependency to
`0.8` in the same step: an application on laravel-rust 0.5 can't use a package built for 0.4.

- **A `lang/<locale>.json` holds no groups.** Laravel for Rust 0.5 reads that file itself and allows only texts and
  plural messages in it. Move each group into a file of its own: `{"nav": {"home": "Home"}}` in `lang/en.json` becomes
  `{"home": "Home"}` in `lang/en/nav.json`, and the key stays `nav.home`. The package names any group it still finds
  when the translations are loaded. Files in `lang/<locale>/` stay as they are.

## From 0.6 to 0.7

Upgrade the application to laravel-rust 0.4 first, as its `docs/upgrade.md` describes, and raise this dependency to
`0.7` in the same step: an application on laravel-rust 0.4 can't use a package built for 0.3. The translation files,
the functions and the framework's validation messages, which the package translates, stay the same.

## From 0.5 to 0.6

- **`translations_once` is on by default.** Inertia pages get the translations once for each locale and version of
  the texts. Let the language menu flush Inertia's prefetch cache after the language changed, as
  [Translations once](https://docs.rs/laravel-rust-localization/latest/laravel_rust_localization/#translations-once) shows:

  ```tsx
  <Form action={updateLocale()} onSuccess={() => router.flushAll()}>
  ```

  Without the flush, a page prefetched before the change can come without any texts. A menu that can't flush turns the
  setting off with `localization.translations_once = false`.
- **`Scope::with_locale` keeps to the languages the application offers.** It matches the locale as `negotiate` does,
  so `de-AT` gives `de`, and a locale the application doesn't offer leaves the scope in the language it had. Before, the
  request ran in that locale, without texts of its own. A middleware that called `negotiate` before `with_locale` can
  pass the user's locale directly; code that relied on switching to a locale outside `APP_LOCALES` adds it there.

## From 0.4 to 0.5

- **`?lang=` no longer sets a cookie.** A locale in the query parameter counts for its own request alone, so a link
  from elsewhere can't change a visitor's language for good. Where visitors choose a language, call
  `remember_locale(&locale)` in that handler: the middleware then answers with the cookie, as it did after `?lang=`.
  See [Keeping a visitor's choice](https://docs.rs/laravel-rust-localization/latest/laravel_rust_localization/#keeping-a-visitors-choice). The field `remember` is gone; code that
  set `localization.remember = false` drops that line.
- **`LocalizationConfig`, `Detected` and `Source` are `#[non_exhaustive]`.** Settings and sources may grow in a minor
  release. Change the fields of the configuration `with_localization_config` hands you, or of
  `LocalizationConfig::default()`, instead of writing the struct as a literal; a `match` on `Source` gets a wildcard
  arm.

## From 0.3 to 0.4

Nothing changes for an application that names no text set. The configuration has a new field, `sets`: code that builds a `LocalizationConfig` with all its fields written out adds `sets: Vec::new()`, and one that uses `..LocalizationConfig::default()` needs no change. To keep the texts of a part a build may leave out apart, see [Text sets](https://docs.rs/laravel-rust-localization/latest/laravel_rust_localization/#text-sets).

## From 0.2 to 0.3

Upgrade the application to laravel-rust 0.3 first, as its `docs/upgrade.md` describes, and raise this dependency to `0.3` in the same step: an application on laravel-rust 0.3 can't use a package built for 0.2. The translation files, the functions and the framework's validation messages, which the package translates, stay the same.

`:count` is written as the message's language writes numbers now: `1.000` and `2,5` in German, where it was `1000` and `2.5`. A test that expects the old text changes with it. In the browser, copy [`js/choose.ts`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/choose.ts) again and fill `:count` with its `written`, so the page writes it as the server does.

## From 0.1 to 0.2

### Translation files: objects of plural forms are plural messages now

An object whose names are all CLDR plural forms (`zero`, `one`, `two`, `few`, `many`, `other`) or exact numbers (`=0`), with texts as values, is read as one plural message, no longer as a group of keys:

```json
{"roles": {"one": ":count role", "other": ":count roles"}}
```

- In 0.1 this was two keys, `roles.one` and `roles.other`. Now it is one key, `roles`: choose its text with `trans_choice("roles", count, ())` or `Translator::choice`, and `trans("roles")` gives the `other` form. Search your code for keys ending in `.one`, `.other`, `.few` and so on.
- Each language must give exactly the forms it uses, or the application stops at startup with the file, key, language and form named. English and German use `one` and `other`; `Locale::plural_forms` lists any language's.
- On the client, the exported translations carry the object as before, so `translations.roles.one` still reads; choose by a number with [`js/choose.ts`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/choose.ts) instead.
- A test that compares the keys of two languages must treat such an object as one key: Polish gives `few` and `many` where German doesn't. A plural message that comes from a fallback language carries that language under `@locale`; skip it there too.

### `LocalizationConfig::problems` is gone

It has been empty since 0.1.1: the framework reports a variable that isn't a locale itself, at startup. Remove calls to it.

### The configuration is a framework section

`LocalizationConfig` derives the framework's `Section`. Its fields, defaults and variables are unchanged, so `with_localization_config` and `config.get::<LocalizationConfig>()` work as before. `LocalizationConfig::from_env` is the derive's now; it reads the same variables.

### New, nothing to change

- `trans_choice`, `Translator::choice`, the `Count` type and the `t_choice` view function.
- `Locale::plural_forms`.
- The JSON validation summary chooses `validation.summary.more_errors` by the number of further errors. If you override it in your language files, write it as a plural message.

## From 0.1.0 to 0.1.1

Nothing to change. `LocalizationConfig::problems` is deprecated and always empty.
