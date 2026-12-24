//! The language of Laravel's own texts: the one this package found, not `APP_LOCALE`.

use std::time::Duration;

use laravel::http::{Next, middleware};
use laravel::lang;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_localization::{Locale, LocalizationExt, PrefersLocale, in_locale_of, number, switch_to_locale_of};

#[laravel::input]
#[validate(anyone)]
struct Contact {
    #[validate(required)]
    name: String,
}

/// Someone who chose a language in their profile.
struct Reader(&'static str);

impl PrefersLocale for Reader {
    fn preferred_locale(&self) -> Option<Locale> {
        self.0.parse().ok()
    }
}

const GERMAN: Reader = Reader("de");

/// The rest of the request in the language of the profile the path names, as an application's middleware does.
#[middleware]
async fn in_the_profiles_language(request: Request, next: Next) -> laravel::Result<Response> {
    let reader = match request.uri().path() {
        "/profile/austrian-english" => Reader("en-AT"),
        _ => Reader("fr"),
    };
    switch_to_locale_of(&reader).await?;

    Ok(next.run(request).await)
}

fn dashboard() -> String {
    lang::get!("Dashboard")
}

async fn dashboard_after_a_pause() -> String {
    tokio::time::sleep(Duration::from_millis(5)).await;
    dashboard()
}

/// A German application, whose `lang/de.json` the framework reads itself.
fn create() -> Application {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .with_envs([("APP_LOCALE", "de"), ("APP_LOCALES", "de,en")])
        .with_localization()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", async || dashboard());
                route.post("/contact", async |Valid(contact): Valid<Contact>| contact.name);
                route
                    .get("/profile/{reader}", async || dashboard())
                    .middleware(in_the_profiles_language);
                route.get("/notes", async || {
                    lang::choice!(1234, ":count note", ":count notes", count = number(1234))
                });
                route.get("/mail", async || {
                    let theirs = in_locale_of(&GERMAN, dashboard_after_a_pause()).await;
                    format!("{theirs}, then {}", dashboard())
                });
                route.get("/beside", async || {
                    let (theirs, ours) =
                        tokio::join!(in_locale_of(&GERMAN, dashboard_after_a_pause()), async { dashboard() });
                    format!("{theirs} beside {ours}")
                });
                route.get("/panicked", async || {
                    let failed = laravel::task::spawn(in_locale_of(&GERMAN, async { panic!("no mail today") })).await;
                    format!("{}: {}", failed.is_ok(), dashboard())
                });
                route.get("/dropped", async || {
                    let endless = in_locale_of(&GERMAN, std::future::pending::<()>());
                    let ended = tokio::time::timeout(Duration::from_millis(5), endless).await;
                    format!("{}: {}", ended.is_ok(), dashboard())
                });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn the_framework_speaks_the_visitors_language_not_the_default(app: Application) {
    app.get("/")
        .header("accept-language", "en")
        .await
        .assert_see("Dashboard");
    app.get("/")
        .header("accept-language", "de")
        .await
        .assert_see("Übersicht");
}

#[laravel::test(app = create)]
async fn validation_messages_the_framework_translates_follow_the_visitor(app: Application) {
    for (language, message) in [
        ("en", "The name field is required."),
        ("de", "Das Feld name ist erforderlich."),
    ] {
        app.post("/contact")
            .header("accept-language", language)
            .json(json!({ "name": "" }))
            .await
            .assert_status(422)
            .assert_json_path("errors.name", [message]);
    }
}

#[laravel::test(app = create)]
async fn a_language_the_application_switched_to_counts_for_the_framework_too(app: Application) {
    app.get("/profile/austrian-english")
        .header("accept-language", "de")
        .await
        .assert_see("Dashboard")
        .assert_header("content-language", "en");
}

#[laravel::test(app = create)]
async fn a_language_the_application_doesnt_offer_leaves_the_request_as_it_is(app: Application) {
    app.get("/profile/french")
        .header("accept-language", "en")
        .await
        .assert_see("Dashboard")
        .assert_header("content-language", "en");
}

#[laravel::test(app = create)]
async fn a_count_is_written_as_the_language_writes_numbers(app: Application) {
    for (language, notes) in [("en", "1,234 notes"), ("de", "1.234 Notizen")] {
        app.get("/notes")
            .header("accept-language", language)
            .await
            .assert_see(notes);
    }
}

#[laravel::test(app = create)]
async fn work_on_someones_behalf_leaves_the_requests_language_alone(app: Application) {
    for (path, page) in [
        ("/mail", "Übersicht, then Dashboard"),
        ("/beside", "Übersicht beside Dashboard"),
        ("/dropped", "false: Dashboard"),
        ("/panicked", "false: Dashboard"),
    ] {
        app.get(path).header("accept-language", "en").await.assert_see(page);
    }
}
