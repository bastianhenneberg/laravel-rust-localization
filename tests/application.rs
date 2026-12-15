//! The package inside an application, as an application uses it.

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_localization::{
    Locale, LocalizationExt, PrefersLocale, forget_locale, in_locale_of, locale, remember_locale,
};

#[laravel::input]
#[validate(anyone)]
struct Contact {
    #[validate(required)]
    name: String,
    #[validate(required, email)]
    email: String,
}

async fn store(Valid(_): Valid<Contact>) -> laravel::Result<&'static str> {
    Ok("sent")
}

/// An application with localization in German and English, and a form that validates.
fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_LOCALES", "en,de"), ("LANG_PATH", "tests/fixtures/app-lang")])
        .with_localization()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/contact", async || "form");
                route.post("/contact", store);
                route.get("/", async || locale().tag());
                route.post("/language/{tag}", choose_language);
                route.post("/language/{tag}/then-fail", choose_language_then_fail);
                route.post("/language/{tag}/then-home", choose_language_and_go_home);
                route.delete("/language", forget_language);
                route.delete("/language/then-fail", forget_language_then_fail);
                route.post("/language/{tag}/then-forget", choose_language_then_forget);
                route.delete("/language/then-choose/{tag}", forget_language_then_choose);
                route.get("/for-a-german-reader", async || {
                    in_locale_of(&Recipient(Some("de")), async { locale().tag() }).await
                });
            });
        })
}

/// A language menu's handler: the visitor's choice, kept for their browser.
async fn choose_language(Params(tag): Params<String>) -> laravel::Result<&'static str> {
    if let Ok(locale) = Locale::parse(&tag) {
        remember_locale(&locale);
    }

    Ok("chosen")
}

async fn choose_language_and_go_home(Params(tag): Params<String>) -> laravel::Result<Redirect> {
    choose_language(Params(tag)).await?;

    Ok(Redirect::to("/"))
}

async fn choose_language_then_fail(Params(tag): Params<String>) -> laravel::Result<&'static str> {
    choose_language(Params(tag)).await?;

    Err(laravel::abort(StatusCode::CONFLICT))
}

/// A language menu's way back to the browser's language.
async fn forget_language() -> &'static str {
    forget_locale();

    "forgotten"
}

async fn forget_language_then_fail() -> laravel::Result<&'static str> {
    forget_locale();

    Err(laravel::abort(StatusCode::CONFLICT))
}

/// Both in one request: the last call counts.
async fn choose_language_then_forget(Params(tag): Params<String>) -> laravel::Result<&'static str> {
    choose_language(Params(tag)).await?;

    Ok(forget_language().await)
}

async fn forget_language_then_choose(Params(tag): Params<String>) -> laravel::Result<&'static str> {
    forget_language().await;

    choose_language(Params(tag)).await
}

fn create() -> Application {
    configure().create()
}

/// Sessions on a path of their own, as an application under `/app` keeps them.
fn create_with_sessions_elsewhere() -> Application {
    configure().with_envs([("SESSION_PATH", "/app")]).create()
}

/// The same application without this package, to compare with what the framework does itself.
fn without_localization() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/contact", async || "form");
                route.post("/contact", store);
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn a_json_response_is_in_the_visitors_language_including_its_summary(app: Application) {
    app.post("/contact")
        .header("accept-language", "de")
        .json(json!({ "name": "", "email": "nope" }))
        .await
        .assert_status(422)
        .assert_exact_json(json!({
            "message": "Das Feld name ist erforderlich. (und 1 weiterer Fehler)",
            "errors": {
                "name": ["Das Feld name ist erforderlich."],
                "email": ["Das Feld email muss eine gültige E-Mail-Adresse sein."],
            },
        }));

    app.post("/contact")
        .header("accept-language", "de")
        .json(json!({ "name": "Ada", "email": "nope" }))
        .await
        .assert_json_path("message", "Das Feld email muss eine gültige E-Mail-Adresse sein.");
}

#[laravel::test(app = create)]
async fn an_english_json_response_reads_as_the_frameworks_own(app: Application) {
    let body = json!({ "name": "", "email": "nope" });
    let ours = app.post("/contact").header("accept-language", "en").json(&body).await;
    let framework = without_localization().post("/contact").json(&body).await;

    ours.assert_status(422);
    framework.assert_status(422);
    assert_eq!(ours.json(), framework.json());
    assert_eq!(ours.json()["message"], "The name field is required. (and 1 more error)");
}

#[laravel::test(app = create)]
async fn a_browser_form_goes_back_with_translated_errors_and_its_input(app: Application) {
    app.get("/contact").await.assert_ok();

    app.post("/contact")
        .header("accept-language", "de")
        .header("referer", "/contact")
        .form([("name", ""), ("email", "ada@example.com")])
        .await
        .assert_redirect_to("/contact")
        .assert_invalid_messages(&[("name", "Das Feld name ist erforderlich.")])
        .assert_session_has_input("email", "ada@example.com");
}

#[laravel::test]
async fn outside_a_request_the_locale_is_the_applications_default() {
    let app = configure().with_envs([("APP_LOCALE", "de")]).create();

    assert_eq!(app.scope(async || locale().tag()).await, "de");
    assert_eq!(locale().tag(), "en", "outside the application");
}

#[test]
fn a_variable_that_is_not_a_locale_stops_the_application() {
    for (variable, value) in [
        ("APP_LOCALE", "nope!"),
        ("APP_FALLBACK_LOCALE", "nope!"),
        ("APP_LOCALES", "en,nope!"),
    ] {
        let error = configure()
            .with_envs([(variable, value)])
            .try_create()
            .expect_err("the application should not start")
            .to_string();

        assert!(error.contains(&format!("`{variable}` is set to `{value}`")), "{error}");
    }
}

/// The package renders invalid input itself, to translate it; it must go back as the framework does.
#[laravel::test(app = create)]
async fn a_translated_form_goes_back_as_the_frameworks_own_does(app: Application) {
    let framework = without_localization();
    let input = [("_form", "contact"), ("name", ""), ("email", "ada@example.com")];

    let translated = app
        .post("/contact")
        .header("accept-language", "de")
        .header("referer", "/contact")
        .form(input)
        .await;
    let untouched = framework
        .post("/contact")
        .header("referer", "/contact")
        .form(input)
        .await;

    for response in [translated, untouched] {
        response
            .assert_status(302)
            .assert_redirect_to("/contact")
            .assert_invalid_in("contact", &["name"])
            .assert_session_has_input("email", "ada@example.com")
            .assert_session_has_input("_form", "contact");
    }
}

struct Recipient(Option<&'static str>);

impl PrefersLocale for Recipient {
    fn preferred_locale(&self) -> Option<Locale> {
        self.0?.parse().ok()
    }
}

#[laravel::test(app = create)]
async fn work_on_someones_behalf_runs_in_their_language(app: Application) {
    let language_of =
        |recipient: Recipient| app.scope(async move || in_locale_of(&recipient, async { locale().tag() }).await);

    assert_eq!(language_of(Recipient(Some("de"))).await, "de");
    assert_eq!(
        language_of(Recipient(Some("de-AT"))).await,
        "de",
        "matched like Accept-Language"
    );
    assert_eq!(
        language_of(Recipient(Some("fr"))).await,
        "en",
        "not offered: the default"
    );
    assert_eq!(language_of(Recipient(None)).await, "en");

    app.get("/for-a-german-reader")
        .header("accept-language", "en")
        .await
        .assert_see("de");
}

#[laravel::test]
async fn settings_in_code_change_what_the_environment_set() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_LOCALES", "en,de"), ("LANG_PATH", "tests/fixtures/app-lang")])
        .with_localization_config(|localization| localization.sources = Vec::new())
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", async || locale().tag());
            });
        })
        .create();

    app.get("/").header("accept-language", "de").await.assert_see("en");
}

#[laravel::test]
async fn an_included_text_set_translates_as_the_files_around_it() {
    let app = configure()
        .with_localization_config(|localization| {
            localization.include("notes");
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/note", async || laravel_rust_localization::trans("messages.note"));
            });
        })
        .create();

    app.get("/note")
        .header("accept-language", "de")
        .await
        .assert_see("Notiz");
    app.get("/note")
        .header("accept-language", "en")
        .await
        .assert_see("Note");
}

#[laravel::test]
async fn an_included_text_set_no_locale_has_stops_the_application() {
    let app = configure()
        .with_localization_config(|localization| {
            localization.include("notse");
        })
        .create();

    let error = app
        .boot()
        .await
        .expect_err("the application should not start")
        .to_string();

    assert!(error.contains("the text set `notse` is included"), "{error}");
}

// A link from elsewhere with `?lang=` changes the language of its own page, never the visitor's for good.
#[laravel::test(app = create)]
async fn a_locale_in_the_query_counts_for_its_request_alone(app: Application) {
    let linked = app.get("/?lang=de").header("accept-language", "en").await;

    linked.assert_see("de").assert_header("content-language", "de");
    assert_eq!(linked.cookie("locale"), None);
    app.get("/")
        .with_cookies_from(&linked)
        .header("accept-language", "en")
        .await
        .assert_see("en");
}

#[laravel::test(app = create)]
async fn a_chosen_language_is_kept_for_the_browser(app: Application) {
    let chosen = app.post("/language/de").header("accept-language", "en").await;

    chosen.assert_ok();
    assert_eq!(chosen.cookie("locale").as_deref(), Some("de"));
    app.get("/")
        .with_cookies_from(&chosen)
        .header("accept-language", "en")
        .await
        .assert_see("de");
}

#[laravel::test(app = create)]
async fn a_choice_whose_page_failed_is_not_kept(app: Application) {
    let failed = app.post("/language/de/then-fail").await;

    failed.assert_status(409);
    assert_eq!(failed.cookie("locale"), None);
}

/// The `Set-Cookie` lines of `response` for the locale cookie, as the browser gets them.
fn locale_cookies(response: &laravel::testing::TestResponse) -> Vec<String> {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter(|value| value.starts_with("locale="))
        .map(str::to_owned)
        .collect()
}

#[laravel::test(app = create)]
async fn the_kept_language_is_a_cookie_scripts_cant_read_sent_on_every_page(app: Application) {
    let cookies = locale_cookies(&app.post("/language/de").await);

    let [cookie] = cookies.as_slice() else {
        panic!("one locale cookie: {cookies:?}");
    };
    assert!(cookie.starts_with("locale=de;"), "{cookie}");
    for attribute in ["HttpOnly", "SameSite=Lax", "Path=/", "Max-Age="] {
        assert!(cookie.contains(attribute), "{attribute} in {cookie}");
    }
}

// A language menu usually answers with a redirect: that is no failure.
#[laravel::test(app = create)]
async fn a_choice_answered_with_a_redirect_is_kept(app: Application) {
    let chosen = app.post("/language/de/then-home").await;

    chosen.assert_redirect();
    assert_eq!(chosen.cookie("locale").as_deref(), Some("de"));
}

#[laravel::test(app = create)]
async fn the_same_choice_again_sends_no_cookie(app: Application) {
    let first = app.post("/language/de").await;
    let again = app.post("/language/de").with_cookies_from(&first).await;

    assert_eq!(locale_cookies(&again), Vec::<String>::new());
}

#[laravel::test(app = create)]
async fn the_cookie_keeps_only_a_locale_the_application_speaks(app: Application) {
    let regional = app.post("/language/de-AT").await;
    let unspoken = app.post("/language/fr").await;

    assert_eq!(regional.cookie("locale").as_deref(), Some("de"));
    assert_eq!(locale_cookies(&unspoken), Vec::<String>::new());
}

#[laravel::test(app = create)]
async fn a_forgotten_language_removes_the_cookie_where_it_was_set(app: Application) {
    let chosen = app.post("/language/de").await;

    let forgotten = app.delete("/language").with_cookies_from(&chosen).await;

    forgotten.assert_ok();
    let cookies = locale_cookies(&forgotten);
    let [cookie] = cookies.as_slice() else {
        panic!("one locale cookie: {cookies:?}");
    };
    assert!(cookie.starts_with("locale=;"), "{cookie}");
    for attribute in ["Path=/", "Max-Age=0"] {
        assert!(cookie.contains(attribute), "{attribute} in {cookie}");
    }
    app.get("/").header("accept-language", "en").await.assert_see("en");
}

#[laravel::test(app = create)]
async fn forgetting_keeps_the_cookie_when_the_page_failed_or_there_is_none(app: Application) {
    let chosen = app.post("/language/de").await;

    let failed = app.delete("/language/then-fail").with_cookies_from(&chosen).await;
    let without = app.delete("/language").await;

    failed.assert_status(409);
    assert_eq!(locale_cookies(&failed), Vec::<String>::new());
    assert_eq!(locale_cookies(&without), Vec::<String>::new());
}

#[laravel::test(app = create_with_sessions_elsewhere)]
async fn the_cookie_is_set_and_removed_on_the_root_whatever_the_session_path(app: Application) {
    let chosen = app.post("/language/de").await;
    let forgotten = app.delete("/language").with_cookies_from(&chosen).await;

    for response in [&chosen, &forgotten] {
        let cookies = locale_cookies(response);
        let [cookie] = cookies.as_slice() else {
            panic!("one locale cookie: {cookies:?}");
        };
        assert!(cookie.split("; ").any(|attribute| attribute == "Path=/"), "{cookie}");
    }
}

#[laravel::test(app = create)]
async fn of_choosing_and_forgetting_in_one_request_the_last_counts(app: Application) {
    let kept = app.post("/language/de").await;

    let forgotten = app.post("/language/de/then-forget").with_cookies_from(&kept).await;
    let chosen = app.delete("/language/then-choose/de").await;

    let removal = locale_cookies(&forgotten);
    assert!(
        matches!(removal.as_slice(), [cookie] if cookie.starts_with("locale=;")),
        "{removal:?}"
    );
    assert_eq!(chosen.cookie("locale").as_deref(), Some("de"));
}

#[laravel::test(app = create)]
async fn a_link_with_another_language_leaves_the_kept_one(app: Application) {
    let chosen = app.post("/language/de").await;

    let linked = app.get("/?lang=en").with_cookies_from(&chosen).await;

    linked.assert_see("en");
    assert_eq!(locale_cookies(&linked), Vec::<String>::new());
    app.get("/").with_cookies_from(&chosen).await.assert_see("de");
}
