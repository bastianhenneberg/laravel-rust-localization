//! An application whose texts are still in groups, `lang/<locale>/<group>.json`, translates them with `laravel::lang`.

use laravel::foundation::ApplicationBuilder;
use laravel::lang;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_localization::LocalizationExt;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/grouped"))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/texts", async || {
                    Json([
                        lang::get!("messages.title"),
                        lang::get!("messages.menu.home"),
                        lang::get!("messages.greeting", name = "Ada"),
                        lang::choice!(0, "messages.roles", "messages.roles"),
                        lang::choice!(1, "messages.roles", "messages.roles"),
                        lang::choice!(2, "messages.roles", "messages.roles"),
                        lang::get!("messages.imprint"),
                        lang::get!("messages.note"),
                    ])
                });
            });
        })
}

/// An application that ships its texts as a deployed one does, without debug mode, and one in development.
fn debug_and_deployed(configure: impl Fn() -> ApplicationBuilder) -> [Application; 2] {
    ["true", "false"].map(|debug| configure().with_env("APP_DEBUG", debug).create())
}

#[laravel::test]
async fn a_group_is_found_under_its_dotted_keys() {
    for app in debug_and_deployed(|| configure().with_localization()) {
        app.get("/texts")
            .header("accept-language", "de")
            .await
            .assert_exact_json(json!([
                "Kontakt",
                "Start",
                "Hallo, Ada!",
                "Keine Rollen",
                "1 Rolle",
                "2 Rollen",
                "Impressum",
                "messages.note",
            ]));
        app.get("/texts")
            .header("accept-language", "en")
            .await
            .assert_exact_json(json!([
                "Contact",
                "Home",
                "Hello, Ada!",
                "No roles",
                "1 role",
                "2 roles",
                "Imprint",
                "messages.note",
            ]));
    }
}

#[laravel::test]
async fn an_included_text_set_adds_to_the_groups_and_replaces_their_texts() {
    let app = configure()
        .with_localization_config(|localization| {
            localization.include("notes");
        })
        .create();

    app.get("/texts")
        .header("accept-language", "de")
        .await
        .assert_json_path("0", "Kontakt und Notizen")
        .assert_json_path("1", "Start")
        .assert_json_path("7", "Notiz");
}

#[laravel::test]
async fn a_text_set_that_isnt_there_stops_the_application() {
    for (set, problem) in [
        (
            "notse",
            "the text set `notse` is included, but no `lang/<locale>/notse` exists",
        ),
        ("../lang", "the text set `../lang` is not a folder name"),
        ("", "the text set `` is not a folder name"),
        (".hidden", "the text set `.hidden` is not a folder name"),
    ] {
        let app = configure()
            .with_localization_config(move |localization| {
                localization.include(set);
            })
            .create();

        let error = app
            .boot()
            .await
            .expect_err("the application should not start")
            .to_string();

        assert!(error.contains(problem), "{error}");
    }
}
