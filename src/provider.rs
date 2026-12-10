use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{ApplicationBuilder, ServiceProvider};
use laravel::http::{IntoResponse, Json, Redirect, Response, StatusCode};
use laravel::validation::InvalidInput;

use crate::catalog::{Catalog, set_folders};
use crate::config::LocalizationConfig;
use crate::detect::{DetectLocale, Detector};
use crate::error::Result;
use crate::locale::Locale;
use crate::translator::Translator;
use crate::validation::ValidationTranslator;

/// What the provider found while it registered, so `boot` can refuse to start with a clear message.
struct Problems(Vec<String>);

/// Builds the translator and the locales an application offers from its configuration, see
/// [`offered`]. The bundled validation messages don't add locales.
pub(crate) fn build(config: &LocalizationConfig, base_path: &Path) -> Result<Built> {
    let lang = if config.lang_path.is_relative() {
        base_path.join(&config.lang_path)
    } else {
        config.lang_path.clone()
    };

    let mut application = Catalog::new();
    application.add_directory(&lang)?;
    let mut problems = Vec::new();
    for set in &config.sets {
        if let Some(problem) = set_problem(&lang, set)? {
            problems.push(problem);
            continue;
        }
        application.add_set(&lang, set)?;
    }

    let (supported, locale_problems) = offered(config, &application.locales());
    problems.extend(locale_problems);

    let mut catalog = if config.bundled_validation {
        Catalog::bundled()?
    } else {
        Catalog::new()
    };
    catalog.append(application);
    let translator = Translator::builder()
        .catalog(catalog)
        .default_locale(config.default_locale.clone())
        .fallback_locale(config.fallback_locale.clone())
        .build();

    Ok(Built {
        translator,
        supported,
        problems,
    })
}

/// What is wrong with an included text set: a name that isn't a plain folder name, which could
/// reach outside the translation directory, or a set no locale has, such as a misspelt one.
fn set_problem(lang: &Path, set: &str) -> Result<Option<String>> {
    let plain = !set.is_empty() && !set.starts_with('.') && !set.contains(['/', '\\']);
    if !plain {
        return Ok(Some(format!(
            "the text set `{set}` is not a folder name, such as `notes`"
        )));
    }
    if !lang.is_dir() || set_folders(lang, set)?.is_empty() {
        return Ok(Some(format!(
            "the text set `{set}` is included, but no `{}` has it",
            lang.join("<locale>").join(set).display()
        )));
    }

    Ok(None)
}

/// What the provider builds from the settings.
pub(crate) struct Built {
    pub(crate) translator: Translator,
    pub(crate) supported: Vec<Locale>,
    /// What is wrong with the settings, so the application refuses to start.
    pub(crate) problems: Vec<String>,
}

/// The locales the application offers, and what is wrong with the settings that choose them.
///
/// Without a list, every locale with translations is offered, plus the default. A list narrows that
/// down: each locale in it needs translations of its own, and the default has to be in it, so the
/// settings can't quietly offer a language with no texts or one nobody listed.
fn offered(config: &LocalizationConfig, translated: &BTreeSet<Locale>) -> (Vec<Locale>, Vec<String>) {
    let default = &config.default_locale;
    if config.supported.is_empty() {
        let mut offered: Vec<Locale> = translated.iter().cloned().collect();
        if !offered.contains(default) {
            offered.insert(0, default.clone());
        }

        return (offered, Vec::new());
    }

    let listed = config.supported.iter().map(Locale::tag).collect::<Vec<_>>().join(",");
    let mut problems: Vec<String> = config
        .supported
        .iter()
        .filter(|locale| !translated.contains(locale))
        .map(|locale| {
            format!(
                "APP_LOCALES lists `{}`, but `{}` has no translations",
                locale.tag(),
                config.lang_path.join(locale.tag()).display()
            )
        })
        .collect();
    if !config.supported.contains(default) {
        problems.push(format!(
            "APP_LOCALE={} is missing from APP_LOCALES={listed}",
            default.tag()
        ));
    }

    (config.supported.clone(), problems)
}

/// Registers translations, locale detection, and localised validation messages.
///
/// It reads the `lang` directory, installs the [`DetectLocale`] middleware for every request,
/// registers the [`Translator`] and [`Detector`] as services (take them as `Inject<Translator>`),
/// and translates the framework's validation messages. With the `minijinja` feature it also adds
/// the `t`, `t_choice`, `locale`, and `dir` functions to views.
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
        let base_path: PathBuf = app.config().app.base_path.clone();

        let Built {
            translator,
            supported,
            problems,
        } = build(&config, &base_path).unwrap_or_else(|error| Built {
            translator: Translator::builder().build(),
            supported: vec![config.default_locale.clone()],
            problems: vec![error.to_string()],
        });
        let detector = Detector::new(&config, supported);

        app.middleware()
            .append(DetectLocale::new(translator.clone(), detector.clone(), &config));

        if config.translate_validation {
            let validation = ValidationTranslator::with_templates(translator.clone(), config.validation_templates);
            let detector = detector.clone();
            // The same rendering the framework gives invalid input, with the messages translated: a
            // JSON request gets its 422, and a browser form gets a redirect back with the errors and
            // its input flashed. Anything else is left to the framework's own error page.
            app.errors()
                .render::<InvalidInput, Response>(move |errors, request, status| {
                    if status.is_server_error() {
                        return None;
                    }
                    // The locale the rest of the request used. Detecting it again from the request this
                    // renderer is given could differ: that request has already passed through the web
                    // group, which drops the plain locale cookie.
                    let locale = crate::current_locale().unwrap_or_else(|| detector.detect(request).locale);
                    let translated = validation.translate(errors, &locale);

                    if request.expects_json() {
                        // The summary is the locale's even when no message was recognised.
                        let errors = translated.as_ref().unwrap_or(errors);
                        let body =
                            serde_json::json!({ "message": validation.summary(errors, &locale), "errors": errors });

                        return Some((status, Json(body)).into_response());
                    }
                    let translated = translated?;
                    if status != StatusCode::UNPROCESSABLE_ENTITY || request.session().is_err() {
                        return None;
                    }

                    Some(
                        Redirect::back()
                            .with_errors(&translated)
                            .with_input(request)
                            .into_response(),
                    )
                });
        }

        #[cfg(feature = "minijinja")]
        app.views().minijinja(crate::view::register);

        app.instance(translator);
        app.instance(detector);
        app.instance(Problems(problems));
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let problems = app.resolve::<Problems>().await?;
        if problems.0.is_empty() {
            return Ok(());
        }

        Err(laravel::abort_with(
            500,
            format!("the localization settings are invalid: {}", problems.0.join("; ")),
        ))
    }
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
    /// ```ignore
    /// use laravel_rust_localization::{LocalizationExt, Source};
    ///
    /// laravel::Application::configure()
    ///     .with_localization_config(|localization| {
    ///         localization.sources = vec![Source::Cookie, Source::AcceptLanguage];
    ///         localization.remember = false;
    ///     })
    ///     .run()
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

    fn settings(default: &str, listed: &[&str]) -> LocalizationConfig {
        LocalizationConfig {
            default_locale: Locale::parse(default).unwrap(),
            supported: locales(listed),
            ..LocalizationConfig::default()
        }
    }

    fn folders(tags: &[&str]) -> BTreeSet<Locale> {
        locales(tags).into_iter().collect()
    }

    #[test]
    fn without_a_list_the_folders_decide_and_the_default_is_always_offered() {
        assert_eq!(
            offered(&settings("en", &[]), &folders(&["de", "en"])),
            (locales(&["de", "en"]), Vec::new())
        );
        assert_eq!(
            offered(&settings("en", &[]), &folders(&["de"])),
            (locales(&["en", "de"]), Vec::new()),
            "the default stays even without its folder"
        );
    }

    #[test]
    fn a_list_narrows_the_folders_down() {
        assert_eq!(
            offered(&settings("en", &["en"]), &folders(&["de", "en"])),
            (locales(&["en"]), Vec::new())
        );
    }

    #[test]
    fn a_listed_locale_without_translations_is_a_problem() {
        let (_, problems) = offered(&settings("en", &["en", "fr"]), &folders(&["de", "en"]));

        assert_eq!(problems, ["APP_LOCALES lists `fr`, but `lang/fr` has no translations"]);
    }

    #[test]
    fn a_list_without_the_default_is_a_problem() {
        let (_, problems) = offered(&settings("de", &["en"]), &folders(&["de", "en"]));

        assert_eq!(problems, ["APP_LOCALE=de is missing from APP_LOCALES=en"]);
    }

    fn fixtures() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
    }

    fn with_sets(sets: &[&str]) -> LocalizationConfig {
        let mut config = LocalizationConfig {
            lang_path: PathBuf::from("app-lang"),
            ..LocalizationConfig::default()
        };
        for set in sets {
            config.include(*set);
        }

        config
    }

    #[test]
    fn an_included_set_adds_to_the_groups_under_their_own_keys() {
        let built = build(&with_sets(&["notes"]), &fixtures()).unwrap();
        let german = Locale::parse("de").unwrap();

        assert!(built.problems.is_empty(), "{:?}", built.problems);
        assert_eq!(built.translator.translate(&german, "messages.note", ()), "Notiz");
        assert_eq!(built.translator.translate(&german, "messages.title", ()), "Kontakt");
    }

    #[test]
    fn a_set_nobody_includes_stays_out() {
        let built = build(&with_sets(&[]), &fixtures()).unwrap();

        assert!(!built.translator.has(&Locale::english(), "messages.note"));
        assert!(!built.translator.has(&Locale::english(), "notes.messages.note"));
    }

    #[test]
    fn a_set_no_locale_has_is_a_problem() {
        let built = build(&with_sets(&["notse"]), &fixtures()).unwrap();

        assert_eq!(
            built.problems,
            [format!(
                "the text set `notse` is included, but no `{}` has it",
                fixtures().join("app-lang/<locale>/notse").display()
            )]
        );
    }

    #[test]
    fn a_set_must_be_a_folder_name() {
        for name in ["", "../lang", "notes/more", ".hidden"] {
            let built = build(&with_sets(&[name]), &fixtures()).unwrap();

            assert_eq!(
                built.problems,
                [format!("the text set `{name}` is not a folder name, such as `notes`")]
            );
        }
    }
}
