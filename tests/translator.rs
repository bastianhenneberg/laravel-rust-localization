//! Translating: the fallback chain, exporting, and loading files.

// Helpers outside `#[test]` count as test code for clippy only inside `cfg(test)`, where they may `expect`.
#![cfg(test)]

use laravel_rust_localization::{Catalog, Locale, Translator};
use serde_json::json;

fn locale(tag: &str) -> Locale {
    tag.parse().expect("a valid locale")
}

fn fixtures() -> Translator {
    Translator::builder()
        .directory(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/lang"))
        .expect("the fixtures load")
        .build()
}

#[test]
fn loads_files_and_groups_from_a_directory() {
    let translator = fixtures();
    let en = locale("en");

    // lang/en.json: keys as they are.
    assert_eq!(
        translator.translate(&en, "Welcome to our site", ()),
        "Welcome to our site"
    );
    // lang/en/nav.json: the `nav` group.
    assert_eq!(translator.translate(&en, "nav.home", ()), "Home");
    // lang/en/messages.json: the `messages` group.
    assert_eq!(
        translator.translate(&en, "messages.greeting", [("name", "Ada")]),
        "Hello, Ada!"
    );
    assert_eq!(
        translator.locales().iter().map(Locale::tag).collect::<Vec<_>>(),
        ["en", "es", "fr", "pt", "pt-BR"]
    );
}

#[test]
fn placeholders_support_capitalized_and_uppercase_forms() {
    let translator = fixtures();
    let en = locale("en");

    assert_eq!(
        translator.translate(&en, "messages.farewell", [("name", "ada")]),
        "Goodbye, Ada."
    );
    assert_eq!(translator.translate(&en, "messages.shout", [("name", "ada")]), "ADA");
    // Without the value, the placeholder is left as written.
    assert_eq!(translator.translate(&en, "messages.shout", ()), ":NAME");
}

#[test]
fn a_regional_locale_falls_back_to_its_language_then_to_english() {
    let translator = fixtures();

    // pt-BR has its own greeting.
    assert_eq!(
        translator.translate(&locale("pt-BR"), "messages.greeting", [("name", "Ana")]),
        "Olá, Ana! (Brasil)"
    );
    // It has no `pt_only`, so it falls back to pt.
    assert_eq!(
        translator.translate(&locale("pt-BR"), "messages.pt_only", ()),
        "Só em português"
    );
    // And a key only English has comes from English.
    assert_eq!(
        translator.translate(&locale("pt-BR"), "messages.only_english", ()),
        "Only in English"
    );
    // fr-CA is not in the catalog at all, so it uses fr.
    assert_eq!(translator.translate(&locale("fr-CA"), "nav.home", ()), "Accueil");
    // fr has no nav.about: English.
    assert_eq!(translator.translate(&locale("fr"), "nav.about", ()), "About us");
}

#[test]
fn chains_in_order_without_repeats() {
    let chain = |translator: &Translator, tag: &str| {
        translator
            .chain(&locale(tag))
            .iter()
            .map(Locale::tag)
            .collect::<Vec<_>>()
    };
    let translator = Translator::builder().build();

    assert_eq!(chain(&translator, "en"), ["en"]);
    assert_eq!(chain(&translator, "en-US"), ["en-US", "en"]);
    assert_eq!(chain(&translator, "fr-CA"), ["fr-CA", "fr", "en"]);
    assert_eq!(chain(&translator, "zh-Hant-TW"), ["zh-Hant-TW", "zh-Hant", "zh", "en"]);

    let custom = Translator::builder().fallback(locale("pt-BR"), locale("pt-PT")).build();
    assert_eq!(chain(&custom, "pt-BR"), ["pt-BR", "pt", "pt-PT", "en"]);

    let german = Translator::builder().fallback_locale(locale("de")).build();
    assert_eq!(
        chain(&german, "fr"),
        ["fr", "de"],
        "English is not special; the fallback locale is"
    );
}

#[test]
fn a_chain_of_custom_fallbacks_ends_even_when_it_loops() {
    let looping = Translator::builder()
        .fallback(locale("aa"), locale("bb"))
        .fallback(locale("bb"), locale("aa"))
        .build();

    let chain = looping.chain(&locale("aa")).iter().map(Locale::tag).collect::<Vec<_>>();
    assert_eq!(chain, ["aa", "bb", "en"]);
}

#[test]
fn a_custom_fallback_is_consulted_before_the_fallback_locale() {
    let mut catalog = Catalog::new();
    catalog
        .add_json(&locale("pt-PT"), None, r#"{"hi": "Olá (Portugal)"}"#)
        .unwrap();
    catalog
        .add_json(&locale("en"), None, r#"{"hi": "Hello", "only_en": "English"}"#)
        .unwrap();
    let translator = Translator::builder()
        .catalog(catalog)
        .fallback(locale("pt-BR"), locale("pt-PT"))
        .build();

    assert_eq!(translator.translate(&locale("pt-BR"), "hi", ()), "Olá (Portugal)");
    assert_eq!(translator.translate(&locale("pt-BR"), "only_en", ()), "English");
}

#[test]
fn a_missing_key_is_returned_or_handled() {
    let plain = fixtures();
    assert_eq!(plain.translate(&locale("fr"), "does.not.exist", ()), "does.not.exist");
    assert!(!plain.has(&locale("fr"), "does.not.exist"));
    assert!(plain.has(&locale("fr"), "nav.about"), "found through the fallback");

    let marked = Translator::builder()
        .on_missing(|locale, key| Some(format!("[{}] {key}", locale.tag())))
        .build();
    assert_eq!(marked.translate(&locale("fr"), "x.y", ()), "[fr] x.y");

    let declined = Translator::builder().on_missing(|_, _| None).build();
    assert_eq!(declined.translate(&locale("fr"), "x.y", ()), "x.y");
}

#[test]
fn a_missing_key_handler_is_not_called_for_found_keys() {
    let translator = fixtures();
    let counted = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = std::sync::Arc::clone(&counted);
    let tracking = Translator::builder()
        .directory(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/lang"))
        .unwrap()
        .on_missing(move |_, _| {
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            None
        })
        .build();

    let _ = (translator, tracking.translate(&locale("en"), "nav.home", ()));
    assert_eq!(counted.load(std::sync::atomic::Ordering::SeqCst), 0);
    let _ = tracking.translate(&locale("en"), "nope", ());
    assert_eq!(counted.load(std::sync::atomic::Ordering::SeqCst), 1);
}

// ------------------------------------------------------------------ export

#[test]
fn exports_a_nested_object_with_fallbacks_applied() {
    let translator = fixtures();

    let fr = translator.export(&locale("fr"), &["nav"]);
    // fr overrides `home`; `about` comes from English.
    assert_eq!(fr, json!({"nav": {"home": "Accueil", "about": "About us"}}));

    let messages = translator.export(&locale("pt-BR"), &["messages"]);
    assert_eq!(messages["messages"]["greeting"], "Olá, :name! (Brasil)");
    assert_eq!(messages["messages"]["pt_only"], "Só em português", "from pt");
    assert_eq!(messages["messages"]["only_english"], "Only in English", "from en");
}

#[test]
fn export_filters_by_group_prefix_exactly() {
    let mut catalog = Catalog::new();
    catalog
        .add_json(
            &locale("en"),
            None,
            r#"{"nav": {"home": "H"}, "navigation": {"home": "N"}, "nav.top": "T"}"#,
        )
        .unwrap();
    let translator = Translator::builder().catalog(catalog).build();

    // `nav` must not also pull in `navigation`.
    let nav = translator.export(&locale("en"), &["nav"]);
    assert!(nav.get("navigation").is_none(), "{nav}");
    assert_eq!(nav["nav"]["home"], "H");
    assert_eq!(
        translator.export(&locale("en"), &["navigation"]),
        json!({"navigation": {"home": "N"}})
    );
    assert_eq!(translator.export(&locale("en"), &["missing"]), json!({}));
}

#[test]
fn export_of_everything_includes_every_group() {
    let translator = fixtures();
    let all = translator.export(&locale("en"), &[]);

    assert!(all["messages"].is_object() && all["nav"].is_object());
    assert_eq!(all["Welcome to our site"], "Welcome to our site");
}

// ------------------------------------------------------------------ the bundled validation messages

#[test]
fn the_bundled_validation_messages_translate() {
    let translator = Translator::builder().bundled().unwrap().build();
    let params = [("attribute", "email")];

    assert_eq!(
        translator.translate(&locale("en"), "validation.required", params),
        "The email field is required."
    );
    assert_eq!(
        translator.translate(&locale("de"), "validation.required", params),
        "Das Feld email ist erforderlich."
    );
    // A region uses its language's file.
    assert_eq!(
        translator.translate(&locale("de-AT"), "validation.required", params),
        "Das Feld email ist erforderlich."
    );
}

#[test]
fn an_applications_files_override_the_bundled_ones() {
    let mut app = Catalog::new();
    app.add_json(
        &locale("de"),
        Some("validation"),
        r#"{"required": ":attribute fehlt!"}"#,
    )
    .unwrap();
    let mut catalog = Catalog::bundled().unwrap();
    catalog.append(app);
    let translator = Translator::builder().catalog(catalog).build();

    assert_eq!(
        translator.translate(&locale("de"), "validation.required", [("attribute", "x")]),
        "x fehlt!"
    );
    // Other keys are still the bundled ones.
    assert!(
        translator
            .translate(&locale("de"), "validation.email", [("attribute", "x")])
            .contains("E-Mail-Adresse")
    );
}

#[test]
fn bundled_then_the_application_via_the_builder() {
    let translator = Translator::builder()
        .bundled()
        .unwrap()
        .directory(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/lang"))
        .unwrap()
        .build();

    // The builder keeps bundled underneath whatever came after.
    assert!(translator.has(&locale("de"), "validation.required"));
    assert!(translator.has(&locale("fr"), "messages.greeting"));
}

#[test]
fn only_a_folder_with_a_translation_file_is_a_locale() {
    let lang = std::env::temp_dir().join(format!("localization-folders-{}", std::process::id()));
    let write = |path: &str, contents: &str| {
        let path = lang.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    };
    write("en/app.json", r#"{"hello": "Hello"}"#);
    write("it/app.json", "{}");
    write("es/notes.txt", "not a translation");
    write(".git/app.json", r#"{"hello": "Hidden"}"#);
    std::fs::create_dir_all(lang.join("fr")).unwrap();

    let mut catalog = Catalog::new();
    catalog.add_directory(&lang).unwrap();
    let locales: Vec<String> = catalog.locales().iter().map(Locale::tag).collect();
    std::fs::remove_dir_all(&lang).unwrap();

    assert_eq!(
        locales,
        ["en", "it"],
        "an empty folder, one without JSON and a hidden one are not locales"
    );
}

#[test]
fn a_locales_own_file_holds_texts_and_plural_messages_but_no_group() {
    let lang = std::env::temp_dir().join(format!("laravel-rust-localization-flat-{}", std::process::id()));
    let write = |contents: &str| {
        std::fs::create_dir_all(&lang).unwrap();
        std::fs::write(lang.join("en.json"), contents).unwrap();
    };
    let load = || {
        Catalog::new()
            .add_directory(&lang)
            .map(|_| ())
            .map_err(|error| error.to_string())
    };

    write(r#"{"Welcome": "Welcome", "roles": {"one": ":count role", "other": ":count roles"}}"#);
    let plural = load();
    write(r#"{"Welcome": "Welcome", "nav": {"home": "Home"}}"#);
    let group = load();
    std::fs::remove_dir_all(&lang).unwrap();

    assert_eq!(
        plural,
        Ok(()),
        "a text and a plural message are what the framework reads too"
    );
    let error = group.expect_err("a group in lang/en.json stops the framework at startup");
    assert!(error.contains("en.json"), "{error}");
    assert!(error.contains("`nav` is a group"), "{error}");
    assert!(error.contains("`en/nav.json`"), "{error}");
}
