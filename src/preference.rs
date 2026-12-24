//! A language someone chose for themselves: for the rest of their request, or for work done on their behalf.

use std::future::poll_fn;
use std::mem;

use laravel::lang;

use crate::detect::Detector;
use crate::locale::Locale;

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

/// Switches the rest of the request to the language `someone` prefers, such as the one a user chose in their profile.
///
/// The preference is matched against the locales the application offers as `Accept-Language` is, so `de-AT` finds
/// `de`. Without one, or with one the application doesn't offer, the request stays in the language it has, so no page
/// comes in a language there are no texts for. `lang::set_locale` alone would take any.
///
/// Call it in a middleware of the application, before the rest of the request runs:
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
/// # use laravel::auth::Auth;
/// # use laravel::http::{Next, middleware};
/// # use laravel::prelude::*;
/// # impl laravel_rust_localization::PrefersLocale for User {
/// #     fn preferred_locale(&self) -> Option<laravel_rust_localization::Locale> {
/// #         self.locale.as_deref()?.parse().ok()
/// #     }
/// # }
/// use laravel_rust_localization::switch_to_locale_of;
///
/// #[middleware]
/// async fn profile_locale(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
///     if let Some(user) = auth.user().await? {
///         switch_to_locale_of(&user).await?;
///     }
///
///     Ok(next.run(request).await)
/// }
/// # fn main() {}
/// ```
///
/// # Errors
///
/// When the application doesn't have the package's provider.
pub async fn switch_to_locale_of(someone: &impl PrefersLocale) -> laravel::Result<()> {
    if let Some(preferred) = someone.preferred_locale()
        && let Some(offered) = laravel::resolve::<Detector>().await?.offered(&preferred)
    {
        lang::set_locale(offered.tag());
    }

    Ok(())
}

/// Runs `work` in the language `recipient` prefers, such as a text message that someone else's request sends them.
///
/// The preference is matched as in [`switch_to_locale_of`]; without one, or with one the application doesn't offer,
/// the work runs in the default locale. It works in a request, a job and a console command alike.
///
/// Don't run several at the same time in tasks of their own (`laravel::task::spawn`): Laravel keeps one language for a
/// whole request, so the texts of one would come in the language of another, also in the rest of the request. `join!`
/// and a job for each are right. Work it starts with `spawn` isn't part of it either: translate the texts first and
/// hand them to the task.
///
/// An email or notification needs less: give the recipient's `Address` their language with `with_locale`, and Laravel
/// writes it in that language.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
/// # impl laravel_rust_localization::PrefersLocale for User {
/// #     fn preferred_locale(&self) -> Option<laravel_rust_localization::Locale> {
/// #         self.locale.as_deref()?.parse().ok()
/// #     }
/// # }
/// # async fn announce(text: String) {}
/// # async fn greet(user: User) {
/// use laravel::lang;
/// use laravel_rust_localization::in_locale_of;
///
/// in_locale_of(&user, async { announce(lang::get!("Your export is ready.")).await }).await;
/// # }
/// # fn main() {}
/// ```
pub async fn in_locale_of<F: IntoFuture>(recipient: &impl PrefersLocale, work: F) -> F::Output {
    let Ok(detector) = laravel::resolve::<Detector>().await else {
        return work.await;
    };
    let locale = recipient
        .preferred_locale()
        .and_then(|preferred| detector.offered(&preferred))
        .unwrap_or_else(|| detector.default_locale().clone());

    in_locale(&locale, work.into_future()).await
}

/// Runs `work` in `locale`, and leaves the language of what runs around it alone.
///
/// The framework keeps one language for a whole request, so `work` has its own only while it is polled: what runs
/// beside it in the same task, as in `join!`, never sees it, and work that is dropped halfway or panics leaves nothing
/// behind. A task of its own that runs at the same moment does see it, and two that set a language each mix them up.
/// Use the framework's own way as soon as it has a public one to run a future in a language.
async fn in_locale<F: Future>(locale: &Locale, work: F) -> F::Output {
    let mut work = Box::pin(work);
    let mut inner = locale.tag();
    poll_fn(|context| {
        let _outer = RestoreLocale(lang::locale());
        lang::set_locale(mem::take(&mut inner));
        let polled = work.as_mut().poll(context);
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
