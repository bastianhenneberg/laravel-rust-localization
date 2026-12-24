//! The locale of the request being handled, and `trans` functions that use it.

use std::future::poll_fn;
use std::mem;
use std::sync::{Arc, Mutex};

use laravel::context::Context;
use laravel::lang;

use crate::config::LocalizationConfig;
use crate::locale::Locale;
use crate::negotiate::negotiate;
use crate::params::Params;
use crate::plural::Count;
use crate::translator::Translator;

/// The translator and locale of the request being handled.
///
/// The [`DetectLocale`](crate::DetectLocale) middleware sets it around the rest of the request, so
/// [`trans`], [`trans_with`], and [`locale`] work anywhere inside a handler or a view without
/// being passed anything.
///
/// A scope follows the request's task. Work that you [spawn](laravel::task::spawn) runs in a
/// task of its own and does not inherit it: capture the scope first with [`Scope::current`], then
/// run the work inside it with [`Scope::run`].
///
/// ```no_run
/// # use laravel_rust_localization::Scope;
/// # async fn send_receipt() {}
/// # fn main() {
/// let scope = Scope::current();
/// laravel::task::spawn(async move {
///     let work = async { send_receipt().await };
///     match scope {
///         Some(scope) => scope.run(work).await,
///         None => work.await,
///     }
/// });
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Scope {
    translator: Translator,
    locale: Locale,
    supported: Option<Arc<[Locale]>>,
    translations_once: bool,
    switched: bool,
}

tokio::task_local! {
    static SCOPE: Scope;
    static SWITCHED_TO: Arc<Mutex<Option<Locale>>>;
}

impl Scope {
    /// A scope for a translator and a locale.
    #[must_use]
    pub const fn new(translator: Translator, locale: Locale) -> Self {
        Self {
            translator,
            locale,
            supported: None,
            translations_once: false,
            switched: false,
        }
    }

    /// The same scope, knowing which locales the application offers. The middleware sets this, so
    /// [`inertia::shared`](crate::inertia::shared) can list them.
    #[must_use]
    pub fn with_supported(mut self, supported: impl Into<Arc<[Locale]>>) -> Self {
        self.supported = Some(supported.into());
        self
    }

    /// The same scope in another locale, such as the one a user chose in their profile: the translator, the locales
    /// the application offers and how Inertia pages get the translations stay as they were.
    ///
    /// While the scope knows the locales the application offers, as the one of [`DetectLocale`](crate::DetectLocale)
    /// does, `locale` is matched against them as [`negotiate`](crate::negotiate) matches a browser's header: `de-AT`
    /// gives `de`, and a locale the application doesn't offer leaves the scope as it is, so no page comes in a
    /// language it has no texts for. A scope started with [`Scope::new`] alone takes `locale` as it is.
    ///
    /// Run the rest of the request in it from a middleware inside [`DetectLocale`](crate::DetectLocale), and the
    /// response's `Content-Language` names this locale instead of the detected one. Where several scopes made with it
    /// run in one request, the last one to start names it.
    ///
    /// ```
    /// use laravel_rust_localization::{Locale, Scope, Translator};
    ///
    /// # fn main() -> Result<(), laravel_rust_localization::LocalizationError> {
    /// let scope = Scope::new(Translator::builder().build(), Locale::english())
    ///     .with_supported([Locale::english(), Locale::parse("de")?]);
    ///
    /// let austrian = scope.clone().with_locale(Locale::parse("de-AT")?);
    /// let french = scope.with_locale(Locale::parse("fr")?);
    ///
    /// assert_eq!(austrian.locale().tag(), "de");
    /// assert_eq!(austrian.supported().map(<[Locale]>::len), Some(2));
    /// assert_eq!(french.locale().tag(), "en");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn with_locale(self, locale: Locale) -> Self {
        let locale = match self.supported.as_deref() {
            Some(supported) => match negotiate(&locale.tag(), supported) {
                Some(offered) => offered,
                None => return self,
            },
            None => locale,
        };

        Self {
            locale,
            switched: true,
            ..self
        }
    }

    /// The same scope, sending Inertia pages the translations once, as
    /// [`LocalizationConfig::translations_once`](crate::LocalizationConfig::translations_once) says.
    pub(crate) const fn sending_translations_once(mut self, once: bool) -> Self {
        self.translations_once = once;
        self
    }

    /// Whether Inertia pages get the translations once instead of on every visit.
    #[cfg(feature = "inertia")]
    pub(crate) const fn translations_once(&self) -> bool {
        self.translations_once
    }

    /// The locales the application offers, when the scope knows them.
    #[must_use]
    pub fn supported(&self) -> Option<&[Locale]> {
        self.supported.as_deref()
    }

    /// The scope of the current task, if it is inside one.
    #[must_use]
    pub fn current() -> Option<Self> {
        SCOPE.try_with(Self::clone).ok()
    }

    /// The translator.
    #[must_use]
    pub const fn translator(&self) -> &Translator {
        &self.translator
    }

    /// The locale.
    #[must_use]
    pub const fn locale(&self) -> &Locale {
        &self.locale
    }

    /// Runs a future inside this scope, and Laravel's own texts, such as those of `lang::get!` and the mails it sends,
    /// in the scope's language too.
    ///
    /// A scope made by [`Scope::with_locale`] sets that language for the rest of the request, and any other scope for
    /// `future` alone. Tasks of one request that run scopes of several languages at the same time mix up the language
    /// of Laravel's own texts, as [`in_locale_of`](crate::in_locale_of) says.
    pub async fn run<F: Future>(self, future: F) -> F::Output {
        let tag = self.locale.tag();
        let for_future_alone = if self.switched {
            set_framework_locale(&tag);
            None
        } else {
            Some(tag)
        };

        with_framework_locale(for_future_alone, self.run_ours(future)).await
    }

    /// Runs a future inside this scope, whose language the framework has already.
    pub(crate) async fn run_ours<F: Future>(self, future: F) -> F::Output {
        if self.switched {
            SWITCHED_TO
                .try_with(|switched_to| {
                    if let Ok(mut switched_to) = switched_to.lock() {
                        *switched_to = Some(self.locale.clone());
                    }
                })
                .unwrap_or_default();
        }
        SCOPE.scope(self, future).await
    }
}

/// Makes `tag` the language of the framework's own texts for the rest of the request, command or job. Outside the
/// application there is none to set.
pub(crate) fn set_framework_locale(tag: &str) {
    if Context::current().is_some() {
        lang::set_locale(tag);
    }
}

/// Runs `future` with `tag`, if there is one, as the language of the framework's own texts, and leaves the language of
/// the work around it alone.
///
/// The framework keeps one language for a whole request, so `future` has its own only while it is polled: work that
/// runs beside it in the same task, as in `join!`, never sees it, and a future that is dropped halfway or panics leaves
/// nothing behind. A task of its own that runs at the same moment does see it, and two that set a language each mix
/// them up; the framework has no public way to give a part of a request its own.
async fn with_framework_locale<F: Future>(tag: Option<String>, future: F) -> F::Output {
    // Boxed, so the futures of nested scopes don't grow with each of them.
    let mut future = Box::pin(future);
    let Some(mut inner) = tag.filter(|_| Context::current().is_some()) else {
        return future.await;
    };

    poll_fn(|context| {
        let _outer = RestoreLocale(lang::locale());
        lang::set_locale(mem::take(&mut inner));
        let polled = future.as_mut().poll(context);
        inner = lang::locale();

        polled
    })
    .await
}

/// Gives the framework its language back when dropped, so a panic in between doesn't leave another one behind.
struct RestoreLocale(String);

impl Drop for RestoreLocale {
    fn drop(&mut self) {
        lang::set_locale(mem::take(&mut self.0));
    }
}

/// Runs `future`, and returns with its output the locale the last scope made by [`Scope::with_locale`] that ran
/// inside it switched to, if any.
pub(crate) async fn noting_switches<F: Future>(future: F) -> (F::Output, Option<Locale>) {
    let switched_to = Arc::new(Mutex::new(None));
    let output = SWITCHED_TO.scope(Arc::clone(&switched_to), future).await;
    let locale = switched_to.lock().ok().and_then(|mut locale| locale.take());

    (output, locale)
}

/// The locale of the current request, or `None` outside one.
#[must_use]
pub fn current_locale() -> Option<Locale> {
    SCOPE.try_with(|scope| scope.locale.clone()).ok()
}

/// The locale of the current request. Outside one, such as in a job or a console command, the
/// application's default locale (`APP_LOCALE`), and English outside the application.
#[must_use]
pub fn locale() -> Locale {
    current_locale().unwrap_or_else(default_locale)
}

fn default_locale() -> Locale {
    // `laravel::config()` panics outside the application, so ask whether we are inside first.
    if Context::current().is_none() {
        return Locale::english();
    }
    let config = laravel::config();

    config
        .get::<LocalizationConfig>()
        .map_or_else(Locale::english, |localization| localization.default_locale.clone())
}

/// Translates a key into the current request's locale.
///
/// Outside a request, and for a key with no translation, it returns the key: a job or a console
/// command translates with a [`Translator`], which it can resolve as a service, and the locale it
/// means.
///
/// ```
/// use laravel_rust_localization::{Catalog, Locale, Scope, Translator, trans};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), laravel_rust_localization::LocalizationError> {
/// let mut catalog = Catalog::new();
/// catalog.add_json(&Locale::parse("fr")?, None, r#"{"hello": "Bonjour"}"#)?;
/// let translator = Translator::builder().catalog(catalog).build();
///
/// assert_eq!(trans("hello"), "hello"); // not inside a request
///
/// let scope = Scope::new(translator, Locale::parse("fr")?);
/// scope.run(async { assert_eq!(trans("hello"), "Bonjour") }).await;
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn trans(key: &str) -> String {
    trans_with(key, ())
}

/// Translates a key with placeholder values. See [`trans`].
#[must_use]
pub fn trans_with(key: &str, params: impl Into<Params>) -> String {
    let params = params.into();

    SCOPE
        .try_with(|scope| scope.translator.translate(&scope.locale, key, params))
        .unwrap_or_else(|_| key.to_owned())
}

/// Translates a plural message into the current request's locale, choosing its text by a number,
/// as Laravel's `trans_choice`. See [`Translator::choice`].
///
/// ```
/// use laravel_rust_localization::{Catalog, Locale, Scope, Translator, trans_choice};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), laravel_rust_localization::LocalizationError> {
/// let mut catalog = Catalog::new();
/// catalog.add_json(&Locale::parse("de")?, None, r#"{"roles": {"one": ":count Rolle", "other": ":count Rollen"}}"#)?;
/// let translator = Translator::builder().catalog(catalog).build();
///
/// let scope = Scope::new(translator, Locale::parse("de")?);
/// scope.run(async { assert_eq!(trans_choice("roles", 2, ()), "2 Rollen") }).await;
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn trans_choice(key: &str, count: impl Into<Count>, params: impl Into<Params>) -> String {
    let (count, params) = (count.into(), params.into());

    SCOPE
        .try_with(|scope| scope.translator.choice(&scope.locale, key, count, params))
        .unwrap_or_else(|_| key.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn notes_only_the_locale_the_application_switched_to() {
        let english = Scope::new(Translator::builder().build(), Locale::english());
        let german = Locale::parse("de").unwrap();
        let french = Locale::parse("fr").unwrap();

        let ((), switched_to) = noting_switches(english.clone().with_locale(german.clone()).run(async {
            Scope::new(Translator::builder().build(), french).run(async {}).await;
        }))
        .await;
        assert_eq!(
            switched_to,
            Some(german),
            "a scope of its own, as for an email, switches nothing"
        );

        let ((), switched_to) = noting_switches(english.run(async {})).await;
        assert_eq!(switched_to, None);
    }

    #[tokio::test]
    async fn the_last_scope_that_switched_names_the_locale() {
        let english = Scope::new(Translator::builder().build(), Locale::english());
        let german = Locale::parse("de").unwrap();
        let french = Locale::parse("fr").unwrap();

        let ((), switched_to) = noting_switches(english.clone().with_locale(german).run(async {
            english.with_locale(french.clone()).run(async {}).await;
        }))
        .await;

        assert_eq!(switched_to, Some(french));
    }

    #[test]
    fn a_locale_the_application_does_not_offer_switches_nothing() {
        let offered = [Locale::english(), Locale::parse("de").unwrap()];
        let english = Scope::new(Translator::builder().build(), Locale::english()).with_supported(offered);

        let french = english.with_locale(Locale::parse("fr").unwrap());

        assert_eq!(french.locale().tag(), "en");
        assert!(!french.switched);
    }
}
