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
/// | `supported` | `APP_LOCALES`, such as `en,fr,pt-BR` | every locale with a file in `lang` |
/// | `sets` | none | no set |
///
/// The default locale and the one a missing translation falls back to are the framework's: `APP_LOCALE` and
/// `APP_FALLBACK_LOCALE`. Leave the second one out: it is English, the language of the texts in the code, and an
/// application that offers English refuses to start with another.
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
    /// The locales the application offers, most preferred first. Empty means every locale with a file in `lang`, such
    /// as `lang/de.json`, plus the default. A list narrows them down: each locale in it needs a file, except English,
    /// the language of the texts in the code, and it has to include the default, or the application refuses to start.
    /// With only one locale there is nothing to detect.
    #[env(with = supported_locales)]
    pub supported: Vec<Locale>,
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
    /// The text sets to load besides the [groups](crate#moving-from-groups) in `lang/<locale>/`, in this order: each
    /// one the groups in `<locale>/<set>/`. See [`include`](Self::include).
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
    /// Loads the text set `set` as well: the groups in `lang/<locale>/<set>/`, under the same keys as the groups in
    /// `lang/<locale>/`. For an application that still has [groups](crate#moving-from-groups); a module whose texts are
    /// in the framework's form registers them itself, with `app.translations(laravel::embed!("lang/notes"))`.
    ///
    /// A set that no locale has, or a name that isn't a plain folder name, stops the application at startup.
    pub fn include(&mut self, set: impl Into<String>) -> &mut Self {
        self.sets.push(set.into());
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
