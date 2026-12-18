use std::path::PathBuf;
use std::str::FromStr;

use laravel::config::{Env, Section};

use crate::error::LocalizationError;
use crate::locale::Locale;

/// Where the locale of a request can come from.
///
/// More sources may come in a minor release: match it with a wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Source {
    /// A query parameter, such as `?lang=fr`. See [`LocalizationConfig::query_parameter`].
    Query,
    /// A cookie. See [`LocalizationConfig::cookie`].
    Cookie,
    /// The browser's `Accept-Language` header.
    AcceptLanguage,
}

/// The settings of the localization package.
///
/// | Field | Variable | Default |
/// | --- | --- | --- |
/// | `default_locale` | `APP_LOCALE` | `en` |
/// | `fallback_locale` | `APP_FALLBACK_LOCALE` | `en` |
/// | `supported` | `APP_LOCALES`, such as `en,fr,pt-BR` | every locale in the translation directory |
/// | `lang_path` | `LANG_PATH` | `lang` |
/// | `sets` | none | no set |
///
/// A variable that isn't a locale stops the application at startup, named among the framework's own
/// problems. Set the rest in code with
/// [`LocalizationExt::with_localization_config`](crate::LocalizationExt::with_localization_config).
///
/// More settings may come in a minor release, so the struct can't be written as a literal: change the fields of the
/// one [`with_localization_config`](crate::LocalizationExt::with_localization_config) hands you, or of
/// `LocalizationConfig::default()`.
#[derive(Clone, Debug, Section)]
#[non_exhaustive]
pub struct LocalizationConfig {
    /// The locale used when a request doesn't name a supported one.
    #[env("APP_LOCALE", default = Locale::english())]
    pub default_locale: Locale,
    /// The locale tried last when a key is missing.
    #[env("APP_FALLBACK_LOCALE", default = Locale::english())]
    pub fallback_locale: Locale,
    /// The locales the application offers, most preferred first. Empty means every locale in the
    /// translation directory, such as `lang/de/`, plus the default. A list narrows them down: each
    /// locale in it needs translations, and it has to include the default, or the application
    /// refuses to start. With only one locale there is nothing to detect.
    #[env(with = supported_locales)]
    pub supported: Vec<Locale>,
    /// The translation directory. A relative path is resolved against the application's base path.
    #[env("LANG_PATH", default = "lang")]
    pub lang_path: PathBuf,
    /// Where to look for a request's locale, in order. The default is the query parameter, the
    /// cookie, and the `Accept-Language` header.
    #[section(default = vec![Source::Query, Source::Cookie, Source::AcceptLanguage])]
    pub sources: Vec<Source>,
    /// The query parameter that names a locale. Defaults to `lang`.
    #[section(default = "lang")]
    pub query_parameter: String,
    /// The cookie that keeps a locale [`remember_locale`](crate::remember_locale) chose. Defaults to `locale`.
    #[section(default = "locale")]
    pub cookie: String,
    /// Whether to load the validation messages that ship with this package. Defaults to `true`.
    #[section(default = true)]
    pub bundled_validation: bool,
    /// Whether to translate the framework's validation messages. Defaults to `true`.
    #[section(default = true)]
    pub translate_validation: bool,
    /// English messages from your own validation rules, as `(rule name, template)`, so they can be
    /// translated too. See [`add_validation_template`](Self::add_validation_template).
    pub validation_templates: Vec<(String, String)>,
    /// The text sets to load besides the translation directory's own files, in this order: each one
    /// the groups in `<locale>/<set>/`, such as `lang/en/notes/app.json`. See [`include`](Self::include).
    pub sets: Vec<String>,
    /// Whether [`inertia::shared`](crate::inertia::shared) sends the translations once for each locale and
    /// version of the texts, instead of on every visit. Defaults to `true`. Let the application's language
    /// menu flush Inertia's prefetch cache after the language changed: a page prefetched before the change comes
    /// in the old language otherwise, and without any translations when the prefetch is answered only after
    /// the change. The guide, under "Translations once", has the line. Turn it off for a language menu that can't
    /// flush.
    #[section(default = true)]
    pub translations_once: bool,
}

impl LocalizationConfig {
    /// Loads the text set `set` as well: the groups in `lang/<locale>/<set>/`, under the same keys as
    /// the groups in `lang/<locale>/`, so a set can add to any of them. A part of an application
    /// that a build may leave out keeps its texts in a set, and names it only when it is built in:
    /// a build without it then has none of its texts.
    ///
    /// A set that no locale has, or a name that isn't a plain folder name, stops the application at
    /// startup. A locale without the set falls back as for any missing key. A locale with no texts
    /// but a set's is offered once the set is included.
    pub fn include(&mut self, set: impl Into<String>) -> &mut Self {
        self.sets.push(set.into());
        self
    }

    /// Teaches the validation translator the English message of one of your own rules, such as
    /// `"The :attribute field must not contain spaces."`. Put its translations under
    /// `validation.<name>` in your language files.
    pub fn add_validation_template(&mut self, name: impl Into<String>, english: impl Into<String>) -> &mut Self {
        self.validation_templates.push((name.into(), english.into()));
        self
    }
}

/// `APP_LOCALES`, a comma-separated list such as `en,de,pt-BR`.
fn supported_locales(env: &Env) -> Option<Vec<Locale>> {
    env.get::<Locales>("APP_LOCALES").map(|Locales(locales)| locales)
}

/// A comma-separated list of locales.
struct Locales(Vec<Locale>);

impl FromStr for Locales {
    type Err = LocalizationError;

    fn from_str(list: &str) -> Result<Self, Self::Err> {
        list.split(',')
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .map(Locale::parse)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}
