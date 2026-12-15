//! The translations an Inertia page gets, on every visit or once.

#![cfg(feature = "inertia")]

use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, middleware};
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_localization::{Locale, LocalizationExt, Scope};

struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn share(&self, _request: &Request) -> impl Future<Output = laravel::Result<Props>> {
        std::future::ready(Ok(laravel_rust_localization::inertia::shared(&["messages"])))
    }

    fn root_view(&self, page: &inertia::RootPage<'_>) -> laravel::Result<laravel::view::Html> {
        Ok(laravel::view::Html::raw(format!(
            "<html><body>{}</body></html>",
            page.body()
        )))
    }
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_LOCALES", "en,de"), ("LANG_PATH", "tests/fixtures/app-lang")])
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", async || {
                    inertia::render("Home", inertia::props! { greeting => "hi" })
                });
            });
        })
}

fn every_visit() -> Application {
    configure()
        .with_localization_config(|localization| localization.translations_once = false)
        .create()
}

fn once() -> Application {
    configure().with_localization().create()
}

/// An application whose own middleware switches every visitor to German, as one that keeps a language in the profile.
fn once_with_a_profile_language() -> Application {
    configure()
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.prepend(profile_language);
            });
        })
        .with_localization()
        .create()
}

#[middleware]
async fn profile_language(request: Request, next: Next) -> laravel::Result<Response> {
    let Some(scope) = Scope::current() else {
        return Ok(next.run(request).await);
    };
    let german = Locale::parse("de").unwrap();

    Ok(scope.with_locale(german).run(next.run(request)).await)
}

fn visit(app: &Application, language: &str, has: Option<&str>) -> laravel::testing::TestRequest {
    let request = app
        .get("/")
        .header("accept-language", language)
        .header("x-inertia", "true");
    match has {
        Some(key) => request.header("x-inertia-except-once-props", key),
        None => request,
    }
}

/// The key the client keeps the page's translations by.
fn once_key(page: &serde_json::Value) -> String {
    let once = page["onceProps"].as_object().expect("once props");
    assert_eq!(once.len(), 1, "{once:?}");
    let (key, prop) = once.iter().next().unwrap();
    assert_eq!(prop["prop"], "translations");
    assert_eq!(prop["expiresAt"], serde_json::Value::Null);

    key.clone()
}

#[laravel::test(app = every_visit)]
async fn turned_off_every_visit_carries_the_translations(app: Application) {
    let page = visit(&app, "de", Some("translations.de.0123456789abcdef"))
        .await
        .assert_ok()
        .json();

    assert_eq!(page["props"]["translations"]["messages"]["title"], "Kontakt");
    assert!(page.get("onceProps").is_none(), "{page}");
}

#[laravel::test(app = once)]
async fn by_default_a_second_visit_comes_without_the_translations(app: Application) {
    let first = visit(&app, "en", None).await.assert_ok().json();
    assert_eq!(first["props"]["translations"]["messages"]["title"], "Contact");
    let key = once_key(&first);
    assert!(key.starts_with("translations.en."), "{key}");

    let second = visit(&app, "en", Some(&key)).await.assert_ok().json();

    assert!(second["props"].get("translations").is_none(), "{second}");
    assert_eq!(second["props"]["locale"], "en");
    assert_eq!(once_key(&second), key);
}

#[laravel::test(app = once)]
async fn once_a_full_page_carries_the_translations(app: Application) {
    let page = app.get("/").header("accept-language", "en").await.assert_ok().text();

    assert!(
        page.contains(r#""translations":{"messages":{"title":"Contact"}}"#),
        "{page}"
    );
}

#[laravel::test(app = once)]
async fn once_another_language_comes_at_once_under_its_own_key(app: Application) {
    let english = once_key(&visit(&app, "en", None).await.json());

    let german = visit(&app, "de", Some(&english)).await.assert_ok().json();

    assert_eq!(german["props"]["translations"]["messages"]["title"], "Kontakt");
    let key = once_key(&german);
    assert!(key.starts_with("translations.de."), "{key}");
    assert_ne!(key, english);
}

#[laravel::test(app = once)]
async fn once_a_client_with_other_texts_gets_the_current_ones(app: Application) {
    let page = visit(&app, "en", Some("translations.en.0123456789abcdef"))
        .await
        .assert_ok()
        .json();

    assert_eq!(page["props"]["translations"]["messages"]["title"], "Contact");
}

#[laravel::test(app = once_with_a_profile_language)]
async fn once_holds_in_the_language_the_application_chooses(app: Application) {
    let first = visit(&app, "en", None)
        .await
        .assert_ok()
        .assert_header("content-language", "de")
        .json();
    assert_eq!(first["props"]["translations"]["messages"]["title"], "Kontakt");
    let key = once_key(&first);
    assert!(key.starts_with("translations.de."), "{key}");

    let second = visit(&app, "en", Some(&key)).await.assert_ok().json();

    assert!(second["props"].get("translations").is_none(), "{second}");
    assert_eq!(second["props"]["locale"], "de");
    assert_eq!(second["props"]["locales"], serde_json::json!(["en", "de"]));
}

/// A partial reload of the page's `only` props, by a client that has the translations under `has`, if any.
fn reload(app: &Application, only: &str, has: Option<&str>) -> laravel::testing::TestRequest {
    visit(app, "en", has)
        .header("x-inertia-partial-component", "Home")
        .header("x-inertia-partial-data", only)
}

#[laravel::test(app = once)]
async fn a_partial_reload_brings_the_translations_only_when_it_asks_for_them(app: Application) {
    let key = once_key(&visit(&app, "en", None).await.json());

    for has in [Some(key.as_str()), None] {
        let greeting = reload(&app, "greeting", has).await.assert_ok().json();
        assert_eq!(greeting["props"]["greeting"], "hi");
        assert!(greeting["props"].get("translations").is_none(), "{greeting}");
    }
    let translations = reload(&app, "translations", Some(&key)).await.assert_ok().json();

    assert_eq!(translations["props"]["translations"]["messages"]["title"], "Contact");
    assert_eq!(once_key(&translations), key);
}
