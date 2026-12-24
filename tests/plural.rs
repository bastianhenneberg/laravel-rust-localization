//! Laravel and `js/choose.ts` choose the same form of a plural text for the same number, and `number` writes it as the
//! browser does.

use std::fs;
use std::path::Path;

use laravel::lang;
use laravel::testing::prelude::*;
use laravel_rust_localization::number;

#[laravel::test]
async fn the_server_takes_the_same_form_as_the_browser_for_every_shared_case() {
    let shared: serde_json::Value = serde_json::from_str(include_str!("fixtures/plural-cases.json")).unwrap();
    let cases = shared["cases"].as_array().unwrap().clone();
    assert_ne!(cases.as_slice(), [] as [serde_json::Value; 0]);
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("plural");
    fs::create_dir_all(base.join("lang")).unwrap();
    let every_form = json!({ "forms": {
        "zero": "zero", "one": "one", "two": "two", "few": "few", "many": "many", "other": "other",
    } });
    for case in &cases {
        let file = format!("lang/{}.json", case["locale"].as_str().unwrap());
        fs::write(base.join(file), every_form.to_string()).unwrap();
    }
    let app = Application::configure().for_testing(&base).create();

    app.scope(async move || {
        for case in cases {
            lang::set_locale(case["locale"].as_str().unwrap());

            assert_eq!(lang::choice!(case["count"], "form", "forms"), case["form"], "{case}");
        }
    })
    .await;
}

#[laravel::test]
async fn the_server_writes_numbers_as_the_browser_does() {
    let shared: serde_json::Value = serde_json::from_str(include_str!("fixtures/written-counts.json")).unwrap();
    let cases = shared["written"].as_array().unwrap().clone();
    assert_ne!(cases.as_slice(), [] as [serde_json::Value; 0]);
    let app = Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .create();

    app.scope(async move || {
        for case in cases {
            lang::set_locale(case["locale"].as_str().unwrap());

            assert_eq!(number(&case["count"]), case["text"], "{case}");
        }
    })
    .await;
}
