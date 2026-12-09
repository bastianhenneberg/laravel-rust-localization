//! Plural messages: choosing by a number in each language, loading, and exporting.

#![cfg(test)]

use laravel_rust_localization::{Catalog, Count, Locale, LocalizationError, Translator};
use serde_json::{Value, json};

fn locale(tag: &str) -> Locale {
    tag.parse().expect("a valid locale")
}

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn translator() -> Translator {
    Translator::builder()
        .directory(fixture("plural"))
        .expect("the fixtures load")
        .build()
}

#[test]
fn each_language_chooses_by_its_own_forms() {
    let translator = translator();
    let choose = |tag: &str, count: i64| translator.choice(&locale(tag), "app.roles", count, ());

    assert_eq!(choose("en", 1), "1 role");
    assert_eq!(choose("en", 2), "2 roles");
    assert_eq!(choose("de", 1), "1 Rolle");
    assert_eq!(choose("de", 21), "21 Rollen");
    assert_eq!(choose("pl", 1), "1 rola");
    assert_eq!(choose("pl", 22), "22 role");
    assert_eq!(choose("pl", 25), "25 ról");
    assert_eq!(choose("ar", 0), "لا أدوار");
    assert_eq!(choose("ar", 2), "دوران");
    assert_eq!(choose("ar", 3), "3 أدوار");
    assert_eq!(choose("ar", 11), "11 دورًا");
    assert_eq!(choose("ar", 100), "100 دور");
}

#[test]
fn an_exact_number_wins_and_count_can_be_set_by_hand() {
    let translator = translator();
    let de = locale("de");

    assert_eq!(translator.choice(&de, "app.roles", 0, ()), "Keine Rollen");
    assert_eq!(
        translator.choice(&de, "app.roles", 3, [("count", "drei")]),
        "drei Rollen"
    );
    assert_eq!(translator.choice(&de, "app.roles", 1.5, ()), "1,5 Rollen");
}

#[test]
fn a_fallback_message_is_chosen_by_the_rules_of_its_own_language() {
    let translator = translator();

    // French and Russian have no `only_english`, and would call 0 and 21 `one`; English calls them
    // `other`, and the English text is used.
    assert_eq!(translator.choice(&locale("fr"), "app.only_english", 0, ()), "0 things");
    assert_eq!(
        translator.choice(&locale("ru"), "app.only_english", 21, ()),
        "21 things"
    );
    assert_eq!(translator.choice(&locale("fr"), "app.only_english", 1, ()), "1 thing");
}

#[test]
fn the_export_names_the_language_of_a_plural_message_from_a_fallback() {
    let export = translator().export(&locale("pl"), &["app"]);

    assert_eq!(export["app"]["only_english"]["@locale"], "en");
    assert!(export["app"]["roles"].get("@locale").is_none(), "{export}");
}

#[test]
fn without_a_number_a_plural_message_is_its_other_form() {
    assert_eq!(
        translator().translate(&locale("en"), "app.roles", [("count", "some")]),
        "some roles"
    );
}

#[test]
fn a_plain_text_is_the_same_for_every_number() {
    let mut catalog = Catalog::new();
    catalog
        .add_json(&locale("ja"), None, r#"{"roles": ":count 件のロール"}"#)
        .expect("valid JSON");
    let translator = Translator::builder().catalog(catalog).build();

    assert_eq!(translator.choice(&locale("ja"), "roles", 1, ()), "1 件のロール");
    assert_eq!(translator.choice(&locale("ja"), "missing", 1, ()), "missing");
}

#[test]
fn a_missing_form_stops_loading_and_names_file_key_language_and_form() {
    let error = Translator::builder()
        .directory(fixture("plural-broken"))
        .expect_err("Polish needs few and many");

    assert!(matches!(error, LocalizationError::InvalidFile { .. }), "{error:?}");
    let message = error.to_string();
    for part in [
        "plural-broken/pl/app.json",
        "`app.roles` in pl",
        "lacks the plural form `few`, `many`",
        "pl uses one, few, many, other",
    ] {
        assert!(message.contains(part), "{part:?} is missing from {message:?}");
    }
}

#[test]
fn a_form_the_language_does_not_use_stops_loading() {
    let mut catalog = Catalog::new();
    let error = catalog
        .add_json(
            &locale("de"),
            Some("app"),
            r#"{"roles": {"one": "1", "few": "f", "other": "n"}}"#,
        )
        .expect_err("German has no few");

    assert!(
        error
            .to_string()
            .contains("`app.roles` in de has the plural form `few`, which de doesn't use"),
        "{error}"
    );
}

#[test]
fn the_export_keeps_plural_messages_whole() {
    assert_eq!(
        translator().export(&locale("de"), &["app"]),
        json!({"app": {
            "roles": {"=0": "Keine Rollen", "one": ":count Rolle", "other": ":count Rollen"},
            "only_english": {"one": ":count thing", "other": ":count things", "@locale": "en"},
        }})
    );
}

/// The same cases `js/choose.test.ts` checks against the browser's `Intl.PluralRules`.
#[test]
fn every_shared_case_takes_the_form_the_browser_gives_it() {
    let cases: Value = serde_json::from_str(include_str!("fixtures/plural-cases.json")).expect("valid JSON");
    for case in cases["cases"].as_array().expect("a list of cases") {
        let tag = case["locale"].as_str().expect("a locale");
        let expected = case["form"].as_str().expect("a form");
        let count = match case["count"].as_i64() {
            Some(whole) => Count::from(whole),
            None => Count::from(case["count"].as_f64().expect("a number")),
        };

        // A message whose text for each form the language uses is the form's name.
        let message: serde_json::Map<String, Value> = locale(tag)
            .plural_forms()
            .into_iter()
            .map(|form| (form.to_owned(), json!(form)))
            .collect();
        let mut catalog = Catalog::new();
        catalog
            .add_json(&locale(tag), None, &json!({ "form": message }).to_string())
            .expect("every form the language uses");
        let translator = Translator::builder().catalog(catalog).build();

        assert_eq!(translator.choice(&locale(tag), "form", count, ()), expected, "{case}");
    }
}

#[test]
fn a_count_is_written_as_the_browser_writes_it_in_the_language_of_the_message() {
    let cases: Value =
        serde_json::from_str(&std::fs::read_to_string(fixture("written-counts.json")).expect("the cases"))
            .expect("JSON");
    let languages = ["en", "de", "pl", "fr", "ja", "ar"];
    let mut catalog = Catalog::new();
    for language in languages {
        catalog
            .add_json(&locale(language), None, r#"{"n": ":count"}"#)
            .expect("a message");
    }
    let translator = Translator::builder().catalog(catalog).build();

    for case in cases["written"].as_array().expect("a list") {
        let tag = case["locale"].as_str().expect("a locale");
        let count = Count::parse(&case["count"].to_string()).expect("a number");
        assert_eq!(
            translator.choice(&locale(tag), "n", count, ()),
            case["text"],
            "{tag} {}",
            case["count"]
        );
    }
}

#[test]
fn a_count_written_out_keeps_its_digits_for_the_plural_form() {
    let translator = translator();
    let en = locale("en");

    assert_eq!(translator.choice(&en, "app.roles", 1, ()), "1 role");
    assert_eq!(translator.choice(&en, "app.roles", 1.0, ()), "1 role");
    let written = Count::parse("1.0").expect("a number");
    assert_eq!(translator.choice(&en, "app.roles", written, ()), "1.0 roles");
    assert_eq!(Count::parse("one"), None);
}
