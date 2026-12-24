//! A language of one's own, for work done on someone's behalf, such as an email to them.

use crate::detect::Detector;
use crate::locale::Locale;
use crate::negotiate::negotiate;
use crate::scope::Scope;
use crate::translator::Translator;

/// Something with a language of its own, such as a user who chose one in their profile.
///
/// ```
/// use laravel_rust_localization::{Locale, PrefersLocale};
///
/// struct User {
///     locale: Option<String>,
/// }
///
/// impl PrefersLocale for User {
///     fn preferred_locale(&self) -> Option<Locale> {
///         self.locale.as_deref()?.parse().ok()
///     }
/// }
/// ```
pub trait PrefersLocale {
    /// The locale it prefers, or `None` to leave the choice to the application.
    fn preferred_locale(&self) -> Option<Locale>;
}

/// Runs `work` in the language `recipient` prefers, such as an email that someone else's request
/// sends them: a guest who asks for a password reset may read another language than the person
/// who gets the link.
///
/// The preference is matched against the locales the application offers as `Accept-Language` is,
/// so `de-AT` finds `de`. Without a preference, or with one the application doesn't offer, the work
/// runs in the default locale. Outside a request it takes the translator from the container, so it
/// works in a job or a console command too.
///
/// Don't run several at the same time in tasks of their own (`laravel::task::spawn`): Laravel keeps one language for a
/// whole request, so its own texts would come in the language of another one. `join!` and a job for each are right.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
/// # use laravel::mail::{self, Mailable, Message};
/// # struct ResetPassword {
/// #     url: String,
/// # }
/// # impl Mailable for ResetPassword {
/// #     fn build(&self) -> laravel::Result<Message> {
/// #         Ok(Message::new().subject(self.url.clone()))
/// #     }
/// # }
/// # impl laravel_rust_localization::PrefersLocale for User {
/// #     fn preferred_locale(&self) -> Option<laravel_rust_localization::Locale> {
/// #         self.locale.as_deref()?.parse().ok()
/// #     }
/// # }
/// # async fn send(user: User, url: String) -> laravel::Result<()> {
/// use laravel_rust_localization::in_locale_of;
///
/// in_locale_of(&user, mail::to(&user.email).send(ResetPassword { url })).await?;
/// # Ok(())
/// # }
/// # fn main() {}
/// ```
pub async fn in_locale_of<F: IntoFuture>(recipient: &impl PrefersLocale, work: F) -> F::Output {
    let (translator, supported) = match Scope::current() {
        Some(scope) => {
            let supported = scope
                .supported()
                .map_or_else(|| scope.translator().locales(), <[Locale]>::to_vec);
            (scope.translator().clone(), supported)
        }
        None => match (
            laravel::resolve::<Translator>().await,
            laravel::resolve::<Detector>().await,
        ) {
            (Ok(translator), Ok(detector)) => ((*translator).clone(), detector.supported().to_vec()),
            _ => return work.await,
        },
    };
    let locale = recipient
        .preferred_locale()
        .and_then(|preferred| negotiate(&preferred.tag(), &supported))
        .unwrap_or_else(|| translator.default_locale().clone());

    Scope::new(translator, locale)
        .with_supported(supported)
        .run(work.into_future())
        .await
}
