mod common;

use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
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

#[laravel::test(app = common::create)]
async fn an_english_json_response_reads_as_the_frameworks_own(app: Application) {
    let body = json!({ "name": "", "email": "nope" });
    let ours = app.post("/contact").header("accept-language", "en").json(&body).await;
    let framework = common::without_localization().post("/contact").json(&body).await;

    ours.assert_status(422);
    framework.assert_status(422);
    assert_eq!(ours.json(), framework.json());
    assert_eq!(ours.json()["message"], "The name field is required. (and 1 more error)");
}

#[laravel::test(app = common::create)]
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
