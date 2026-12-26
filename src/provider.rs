use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{ApplicationBuilder, ServiceProvider};

use crate::config::LocalizationConfig;
use crate::detect::{DetectLocale, Detector};
use crate::error::Result;
use crate::files::{self, Translations};
use crate::groups;
use crate::locale::Locale;

/// What the provider found while it registered, so `boot` can refuse to start with a clear message.
struct Problems(Vec<String>);

/// How many texts the application still keeps in groups, for the reminder at startup.
struct TextsInGroups(usize);

/// The locales an application offers, and what is wrong with the settings that choose them.
///
/// Without a list, every locale with translations is offered, plus the default. A list narrows that down: each locale
/// in it needs translations, and the default has to be in it, so the settings can't quietly offer a language with no
/// texts or one nobody listed. English needs none: it is the language of the texts in the code.
fn offered(config: &LocalizationConfig, default: &Locale, translated: &Translations) -> (Vec<Locale>, Vec<String>) {
    if config.supported.is_empty() {
        let mut offered: Vec<Locale> = translated.keys().cloned().collect();
        if !offered.contains(default) {
            offered.insert(0, default.clone());
        }

        return (offered, Vec::new());
    }

    let mut problems: Vec<String> = config
        .supported
        .iter()
        .filter(|locale| !translated.contains_key(locale) && **locale != Locale::english())
        .map(|locale| format!("APP_LOCALES lists `{0}`, but there is no `lang/{0}.json`", locale.tag()))
        .collect();
    if !config.supported.contains(default) {
        let listed = config.supported.iter().map(Locale::tag).collect::<Vec<_>>().join(",");
        problems.push(format!(
            "APP_LOCALE={} is missing from APP_LOCALES={listed}",
            default.tag()
        ));
    }

    (config.supported.clone(), problems)
}

/// What is wrong with falling back to a language other than English where English is offered.
///
/// The key of a text is its English, so `lang/en.json` leaves out what English says as the key does. All of that would
/// count as missing, and an English visitor would read the fallback's translation.
fn fallback_problem(fallback: &Locale, offered: &[Locale]) -> Option<String> {
    let is_english = |locale: &Locale| locale.language() == "en";

    (!is_english(fallback) && offered.iter().any(is_english)).then(|| {
        format!(
            "with APP_FALLBACK_LOCALE={}, English visitors would read that language: remove the setting, and a text \
             without a translation stays English",
            fallback.tag()
        )
    })
}

/// Registers locale detection, the German translation of Laravel's own messages, and what Inertia pages and views need
/// to know about the language.
///
/// It installs the [`DetectLocale`] middleware for every request and registers the [`Detector`] as a service. The texts
/// themselves are the framework's to read and translate, with `laravel::lang`. With the `minijinja` feature it also
/// adds the `locale` and `dir` functions to views.
///
/// Use [`LocalizationExt::with_localization`] to add it.
#[derive(Debug)]
pub struct LocalizationServiceProvider;

impl ServiceProvider for LocalizationServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<LocalizationConfig>().clone();
        let settings = &app.config().app;
        let lang = settings.base_path.join("lang");
        let mut problems = Vec::new();
        let default = named("APP_LOCALE", &settings.locale, &mut problems);
        let fallback = named("APP_FALLBACK_LOCALE", &settings.fallback_locale, &mut problems);

        app.translations(laravel::embed!("lang"));

        for set in &config.sets {
            let problem = noted(groups::set_problem(&lang, set), &mut problems);
            problems.extend(problem);
        }
        let mut translations = noted(groups::read(&lang, &config.sets), &mut problems);
        app.instance(TextsInGroups(translations.values().map(serde_json::Map::len).sum()));
        app.translations(groups::embedded(&translations));
        for (locale, texts) in noted(files::read(&lang), &mut problems) {
            translations.entry(locale).or_default().extend(texts);
        }

        let (supported, locale_problems) = offered(&config, &default, &translations);
        problems.extend(locale_problems);
        problems.extend(fallback_problem(&fallback, &supported));
        let detector = Detector::new(&config, default, supported);

        app.middleware().append(DetectLocale::new(detector.clone()));
        #[cfg(feature = "minijinja")]
        app.views().minijinja(crate::view::register);
        #[cfg(feature = "inertia")]
        app.instance(crate::inertia::PageTexts::new(
            translations,
            detector.supported(),
            fallback,
            config.translations_once,
        ));
        app.instance(detector);
        app.instance(Problems(problems));
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let problems = app.resolve::<Problems>().await?;
        if !problems.0.is_empty() {
            return Err(laravel::abort_with(
                500,
                format!("the localization settings are invalid: {}", problems.0.join("; ")),
            ));
        }

        let in_groups = app.resolve::<TextsInGroups>().await?.0;
        if in_groups > 0 {
            tracing::warn!(
                "{in_groups} translations are still in groups, `lang/<locale>/<group>.json`, which \
                 laravel-rust-localization stops reading in 1.0: move them to \
                 `lang/<locale>.json` by their English text"
            );
        }

        Ok(())
    }
}

/// The locale that `variable` is set to. One that isn't a locale is a problem, and English stands in for it.
fn named(variable: &str, tag: &str, problems: &mut Vec<String>) -> Locale {
    Locale::parse(tag).unwrap_or_else(|_| {
        problems.push(format!("{variable}={tag} is not a locale, such as `en` or `pt-BR`"));
        Locale::english()
    })
}

/// What was read, or nothing and a problem.
fn noted<T: Default>(read: Result<T>, problems: &mut Vec<String>) -> T {
    read.unwrap_or_else(|error| {
        problems.push(error.to_string());
        T::default()
    })
}

/// Adds localization to an application.
pub trait LocalizationExt: Sized {
    /// Registers [`LocalizationServiceProvider`] with the settings from the environment.
    #[must_use]
    fn with_localization(self) -> Self;

    /// Registers the provider and adjusts its settings. Fields you don't change keep their
    /// defaults and the environment's values.
    ///
    /// Use this *instead of* [`with_localization`](LocalizationExt::with_localization), not as well.
    ///
    /// ```no_run
    /// use laravel_rust_localization::{LocalizationExt, Source};
    ///
    /// # fn configure() -> laravel::foundation::ApplicationBuilder {
    /// laravel::Application::configure()
    ///     .with_localization_config(|localization| {
    ///         localization.sources = vec![Source::Cookie, Source::AcceptLanguage];
    ///     })
    /// # }
    /// ```
    #[must_use]
    fn with_localization_config(self, configure: impl FnOnce(&mut LocalizationConfig) + 'static) -> Self;
}

impl LocalizationExt for ApplicationBuilder {
    fn with_localization(self) -> Self {
        self.with_localization_config(|_| {})
    }

    fn with_localization_config(self, configure: impl FnOnce(&mut LocalizationConfig) + 'static) -> Self {
        self.with_providers(|providers| {
            providers.add(LocalizationServiceProvider);
        })
        .with_config(move |config, _| configure(config.section_mut::<LocalizationConfig>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locales(tags: &[&str]) -> Vec<Locale> {
        tags.iter().map(|tag| Locale::parse(tag).unwrap()).collect()
    }

    fn offered_with(default: &str, listed: &[&str], files: &[&str]) -> (Vec<Locale>, Vec<String>) {
        let config = LocalizationConfig {
            supported: locales(listed),
            ..LocalizationConfig::default()
        };
        let translated = locales(files)
            .into_iter()
            .map(|locale| (locale, serde_json::Map::new()))
            .collect();

        offered(&config, &Locale::parse(default).unwrap(), &translated)
    }

    #[test]
    fn without_a_list_the_files_decide_and_the_default_is_always_offered() {
        assert_eq!(
            offered_with("en", &[], &["de", "en"]),
            (locales(&["de", "en"]), Vec::new())
        );
        assert_eq!(
            offered_with("en", &[], &["de"]),
            (locales(&["en", "de"]), Vec::new()),
            "the default stays even without its file"
        );
        assert_eq!(offered_with("de", &[], &["de"]), (locales(&["de"]), Vec::new()));
    }

    #[test]
    fn a_list_narrows_the_files_down() {
        assert_eq!(
            offered_with("en", &["en"], &["de", "en"]),
            (locales(&["en"]), Vec::new())
        );
    }

    #[test]
    fn a_listed_locale_needs_a_file_unless_it_is_english() {
        let (offered, problems) = offered_with("de", &["de", "en", "fr"], &["de"]);

        assert_eq!(offered, locales(&["de", "en", "fr"]));
        assert_eq!(problems, ["APP_LOCALES lists `fr`, but there is no `lang/fr.json`"]);
    }

    #[test]
    fn a_foreign_fallback_is_a_problem_only_where_english_is_offered() {
        let is_problem = |fallback: &str, offered: &[&str]| {
            fallback_problem(&Locale::parse(fallback).unwrap(), &locales(offered)).is_some()
        };

        assert!(is_problem("de", &["de", "en"]));
        assert!(is_problem("de", &["de", "en-GB"]), "English of a region is English");
        assert!(!is_problem("en", &["de", "en"]));
        assert!(!is_problem("en-GB", &["de", "en"]));
        assert!(!is_problem("de", &["de", "fr"]));
    }

    #[test]
    fn a_list_without_the_default_is_a_problem() {
        let (_, problems) = offered_with("de", &["en"], &["de", "en"]);

        assert_eq!(problems, ["APP_LOCALE=de is missing from APP_LOCALES=en"]);
    }
}
