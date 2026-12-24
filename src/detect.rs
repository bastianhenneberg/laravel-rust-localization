//! Finding the locale of a request, and the middleware that applies it.

use std::sync::{Arc, Mutex};

use laravel::cookie::{Cookie, SameSite};
use laravel::http::{Middleware, Next, Request, Response};

use crate::config::{LocalizationConfig, Source};
use crate::locale::Locale;
use crate::negotiate::negotiate;
use crate::scope::{Scope, noting_switches, set_framework_locale};
use crate::translator::Translator;

/// How a request's locale was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Detected {
    /// The locale to use. Always one the application supports.
    pub locale: Locale,
    /// Where it came from, or `None` when nothing named a supported locale and the default was used.
    pub source: Option<Source>,
}

/// Finds the locale of a request.
///
/// The sources are tried in order, and the first that names a *supported* locale wins:
///
/// - **Query**: `?lang=fr`, for this request alone. It is matched like `Accept-Language`, so `?lang=fr-CA` finds `fr`.
/// - **Cookie**: the choice [`remember_locale`] kept, matched the same way.
/// - **Accept-Language**: the browser's preferences. See [`negotiate`].
///
/// When none match, the default locale is used.
#[derive(Clone, Debug)]
pub struct Detector {
    supported: Arc<[Locale]>,
    default: Locale,
    sources: Vec<Source>,
    query_parameter: String,
    cookie: String,
}

impl Detector {
    /// A detector for a configuration and the locales that are supported. The default locale is
    /// supported whether or not it is listed.
    #[must_use]
    pub fn new(config: &LocalizationConfig, mut supported: Vec<Locale>) -> Self {
        if !supported.contains(&config.default_locale) {
            supported.push(config.default_locale.clone());
        }

        Self {
            supported: supported.into(),
            default: config.default_locale.clone(),
            sources: config.sources.clone(),
            query_parameter: config.query_parameter.clone(),
            cookie: config.cookie.clone(),
        }
    }

    /// The locales that can be chosen.
    #[must_use]
    pub fn supported(&self) -> &[Locale] {
        &self.supported
    }

    /// Whether there is a locale to choose: with only one, nothing is detected and pages hide the
    /// switcher.
    #[must_use]
    pub fn offers_a_choice(&self) -> bool {
        self.supported.len() > 1
    }

    /// Detects a request's locale.
    #[must_use]
    pub fn detect(&self, request: &Request) -> Detected {
        let sources = if self.offers_a_choice() {
            self.sources.as_slice()
        } else {
            &[]
        };
        for source in sources {
            let found = match source {
                Source::Query => request
                    .uri()
                    .query()
                    .and_then(|query| query_value(query, &self.query_parameter))
                    .and_then(|value| negotiate(&value, &self.supported)),
                Source::Cookie => request
                    .cookie(&self.cookie)
                    .and_then(|value| negotiate(&value, &self.supported)),
                Source::AcceptLanguage => request
                    .header("accept-language")
                    .and_then(|header| negotiate(header, &self.supported)),
            };

            if let Some(locale) = found {
                return Detected {
                    locale,
                    source: Some(*source),
                };
            }
        }

        Detected {
            locale: self.default.clone(),
            source: None,
        }
    }

    /// Whether `Accept-Language` can decide a request's locale, so a response varies by it.
    #[must_use]
    pub fn uses_accept_language(&self) -> bool {
        self.offers_a_choice() && self.sources.contains(&Source::AcceptLanguage)
    }

    /// Whether the cookie can decide a request's locale, so a response varies by it.
    #[must_use]
    pub fn uses_cookie(&self) -> bool {
        self.offers_a_choice() && self.sources.contains(&Source::Cookie)
    }
}

/// The value of a query parameter, without decoding: a locale tag has nothing to decode, and a value
/// that needed it isn't a locale.
fn query_value(query: &str, name: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then(|| value.to_owned())
    })
}

tokio::task_local! {
    static CHOSEN: Arc<Mutex<Option<Choice>>>;
}

/// What the current request chose to keep for its browser: the last call of [`remember_locale`] or
/// [`forget_locale`] counts.
#[derive(Debug)]
enum Choice {
    Remember(Locale),
    Forget,
}

fn choose(choice: Choice) {
    CHOSEN
        .try_with(|chosen| {
            if let Ok(mut chosen) = chosen.lock() {
                *chosen = Some(choice);
            }
        })
        .unwrap_or_default();
}

/// Keeps `locale` for the browser of the current request: its answer brings the cookie that the cookie source reads,
/// for as long as the browser keeps it.
///
/// Call it where a visitor chooses a language, such as the handler of a language menu. A locale in the query parameter
/// counts for its own request alone, so a link from elsewhere can't change a visitor's language for good. Don't set the
/// cookie in the handler: the `web` group would encrypt it, and the [`DetectLocale`] middleware, which reads it before
/// the group decrypts, would no longer find it. So the middleware sets it, unless the answer is an error (`4xx` or
/// `5xx`): a redirect, the usual answer of a language menu, keeps the choice. It keeps the supported locale `locale`
/// matches, such as `de` for `de-AT`, and nothing for a locale the application doesn't speak.
///
/// Outside a request the middleware serves, this does nothing, and so it does in a task started with `tokio::spawn`,
/// which leaves the request behind.
///
/// ```no_run
/// use laravel::prelude::*;
/// use laravel_rust_localization::{Locale, remember_locale};
///
/// #[laravel::input]
/// #[validate(anyone)]
/// struct Chosen {
///     #[validate(required)]
///     locale: String,
/// }
///
/// async fn update(Valid(chosen): Valid<Chosen>) -> laravel::Result<Redirect> {
///     if let Ok(locale) = Locale::parse(&chosen.locale) {
///         remember_locale(&locale);
///     }
///
///     Ok(Redirect::back())
/// }
/// ```
pub fn remember_locale(locale: &Locale) {
    choose(Choice::Remember(locale.clone()));
}

/// Forgets the locale [`remember_locale`] kept for the browser of the current request.
///
/// Its answer removes the cookie, on the path `/` where the middleware set it, so the next request detects the locale
/// again from the browser's header. As with [`remember_locale`], the middleware does it, unless the answer is an
/// error, and the last of the two that a request calls counts.
///
/// Call it where a visitor goes back to the browser's language, such as an entry "Browser language" in the language
/// menu. Outside a request the middleware serves, this does nothing.
///
/// ```no_run
/// use laravel::prelude::*;
/// use laravel_rust_localization::forget_locale;
///
/// async fn destroy() -> Redirect {
///     forget_locale();
///
///     Redirect::back()
/// }
/// ```
pub fn forget_locale() {
    choose(Choice::Forget);
}

/// Sets the locale of each request.
///
/// It detects the locale with a [`Detector`], runs the rest of the request inside a [`Scope`] (so
/// [`trans`](crate::trans) and [`locale`](crate::locale) work), sets the language of Laravel's own texts with
/// `laravel::lang::set_locale`, and adds to the response:
///
/// - `Content-Language: <locale>`, or the locale a middleware of the application switched to with
///   [`Scope::with_locale`];
/// - `Vary: Accept-Language`, when the browser's header can decide the locale, so a cache doesn't
///   serve one language to everyone;
/// - the cookie that keeps a locale, when the request chose one with [`remember_locale`] and its answer is no error.
///
/// [`with_localization`](crate::LocalizationExt::with_localization) adds it to the application for
/// you, as global middleware.
#[derive(Clone, Debug)]
pub struct DetectLocale {
    translator: Translator,
    detector: Arc<Detector>,
    cookie: String,
    translations_once: bool,
}

impl DetectLocale {
    /// Middleware for a translator, detector, and configuration.
    #[must_use]
    pub fn new(translator: Translator, detector: Detector, config: &LocalizationConfig) -> Self {
        Self {
            translator,
            detector: Arc::new(detector),
            cookie: config.cookie.clone(),
            translations_once: config.translations_once,
        }
    }
}

impl Middleware for DetectLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let detected = self.detector.detect(&request);
        let current_cookie = request.cookie(&self.cookie);

        let scope = Scope::new(self.translator.clone(), detected.locale.clone())
            .with_supported(Arc::clone(&self.detector.supported))
            .sending_translations_once(self.translations_once);
        // For the whole request, also for the errors rendered and the jobs dispatched on its way out.
        set_framework_locale(&detected.locale.tag());
        let chosen = Arc::new(Mutex::new(None));
        let (mut response, switched_to) =
            noting_switches(CHOSEN.scope(Arc::clone(&chosen), scope.run_ours(next.run(request)))).await;

        // The locale the page is in: the one the application switched to, if it did. A handler that set its own
        // `Content-Language` knows better still.
        let tag = switched_to.unwrap_or(detected.locale).tag();
        if !response.headers().contains_key("content-language")
            && let Ok(value) = laravel::http::HeaderValue::from_str(&tag)
        {
            response.headers_mut().insert("content-language", value);
        }
        // The page depends on whatever chose the locale, so a cache must not share it between visitors
        // who differ in those.
        for (used, header) in [
            (self.detector.uses_accept_language(), "Accept-Language"),
            (self.detector.uses_cookie(), "Cookie"),
        ] {
            let already = response.headers().get_all("vary").iter().any(|value| {
                value.to_str().is_ok_and(|vary| {
                    vary.split(',')
                        .any(|part| part.trim().eq_ignore_ascii_case(header) || part.trim() == "*")
                })
            });
            if used && !already {
                response
                    .headers_mut()
                    .append("vary", laravel::http::HeaderValue::from_static(header));
            }
        }

        // Not from a page that failed: a choice that didn't go through isn't one to keep.
        // Matched as the query and the cookie are, so the cookie keeps only a locale the application speaks.
        let succeeded = !response.status().is_client_error() && !response.status().is_server_error();
        match chosen.lock().ok().and_then(|mut chosen| chosen.take()) {
            Some(Choice::Remember(locale)) if succeeded => {
                if let Some(chosen) = negotiate(&locale.tag(), &self.detector.supported)
                    && current_cookie.as_deref() != Some(chosen.tag().as_str())
                {
                    response = response.with_cookie(
                        Cookie::new(self.cookie.clone(), chosen.tag())
                            .forever()
                            .path("/")
                            .same_site(SameSite::Lax),
                    );
                }
            }
            Some(Choice::Forget) if succeeded && current_cookie.is_some() => {
                response = response.without_cookie(Cookie::new(self.cookie.clone(), "").path("/"));
            }
            _ => {}
        }

        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detector(tags: &[&str]) -> Detector {
        let supported = tags.iter().map(|tag| Locale::parse(tag).unwrap()).collect();
        Detector::new(&LocalizationConfig::default(), supported)
    }

    #[test]
    fn a_single_locale_leaves_nothing_to_detect() {
        let only_english = detector(&["en"]);
        assert!(!only_english.offers_a_choice());
        assert!(!only_english.uses_accept_language());
        assert!(!only_english.uses_cookie());

        let two = detector(&["en", "de"]);
        assert!(two.offers_a_choice());
        assert!(two.uses_accept_language());
        assert!(two.uses_cookie());

        assert!(
            detector(&["de"]).offers_a_choice(),
            "the default locale is always offered"
        );
    }

    #[test]
    fn reads_a_query_parameter_without_decoding() {
        assert_eq!(query_value("lang=fr", "lang").as_deref(), Some("fr"));
        assert_eq!(query_value("a=1&lang=pt-BR&b=2", "lang").as_deref(), Some("pt-BR"));
        assert_eq!(query_value("a=1", "lang"), None);
        assert_eq!(
            query_value("language=fr", "lang"),
            None,
            "a longer name is a different parameter"
        );
        assert_eq!(query_value("lang", "lang"), None, "no value");
        assert_eq!(query_value("", "lang"), None);
        assert_eq!(
            query_value("lang=fr&lang=de", "lang").as_deref(),
            Some("fr"),
            "the first one"
        );
    }
}
