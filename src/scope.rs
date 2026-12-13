//! The locale of the request being handled, and `trans` functions that use it.

use std::sync::Arc;

use crate::config::LocalizationConfig;
use crate::locale::Locale;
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
/// ```ignore
/// let scope = Scope::current();
/// laravel::task::spawn(async move {
///     let work = async { send_receipt().await };
///     match scope {
///         Some(scope) => scope.run(work).await,
///         None => work.await,
///     }
/// });
/// ```
#[derive(Clone, Debug)]
pub struct Scope {
    translator: Translator,
    locale: Locale,
    supported: Option<Arc<[Locale]>>,
    translations_once: bool,
}

tokio::task_local! {
    static SCOPE: Scope;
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
        }
    }

    /// The same scope, knowing which locales the application offers. The middleware sets this, so
    /// [`inertia::shared`](crate::inertia::shared) can list them.
    #[must_use]
    pub fn with_supported(mut self, supported: impl Into<Arc<[Locale]>>) -> Self {
        self.supported = Some(supported.into());
        self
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

    /// Runs a future inside this scope.
    pub async fn run<F: Future>(self, future: F) -> F::Output {
        SCOPE.scope(self, future).await
    }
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
    if laravel::context::Context::current().is_none() {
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
