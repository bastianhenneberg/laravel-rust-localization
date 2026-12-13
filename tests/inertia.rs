//! The translations an Inertia page gets, on every visit or once.

#![cfg(feature = "inertia")]

use laravel::foundation::ApplicationBuilder;
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_localization::LocalizationExt;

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
    configure().with_localization().create()
}

fn once() -> Application {
    configure()
        .with_localization_config(|localization| localization.translations_once = true)
        .create()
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
async fn by_default_every_visit_carries_the_translations(app: Application) {
    let page = visit(&app, "de", Some("translations.de.0123456789abcdef"))
        .await
        .assert_ok()
        .json();

    assert_eq!(page["props"]["translations"]["messages"]["title"], "Kontakt");
    assert!(page.get("onceProps").is_none(), "{page}");
}

#[laravel::test(app = once)]
async fn once_on_a_second_visit_comes_without_the_translations(app: Application) {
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
