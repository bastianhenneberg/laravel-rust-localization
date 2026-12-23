//! Translations compiled into the binary with `laravel::embed!`, as a package ships them.

// Helpers outside `#[test]` count as test code for clippy only inside `cfg(test)`, where they may `expect`.
#![cfg(test)]

use laravel_rust_localization::{Catalog, Locale, Translator};

fn locale(tag: &str) -> Locale {
    tag.parse().expect("a valid locale")
}

fn embedded() -> laravel::embed::Embedded {
    laravel::embed!("tests/fixtures/lang")
}

#[test]
fn loads_a_locales_file_and_its_groups_from_embedded_files() {
    let mut catalog = Catalog::new();
    catalog
        .add_embedded(embedded(), &["en", "fr"], &["messages", "nav", "pages"])
        .unwrap();
    let translator = Translator::builder().catalog(catalog).build();

    // lang/fr.json
    assert_eq!(
        translator.translate(&locale("fr"), "Welcome to our site", ()),
        "Bienvenue sur notre site"
    );
    // lang/en/nav.json and lang/fr/nav.json
    assert_eq!(translator.translate(&locale("en"), "nav.home", ()), "Home");
    assert_eq!(translator.translate(&locale("fr"), "nav.home", ()), "Accueil");
    // lang/en/messages.json and lang/fr/messages.json: the `messages` group.
    assert_eq!(
        translator.translate(&locale("en"), "messages.greeting", [("name", "Ada")]),
        "Hello, Ada!"
    );
    assert_eq!(
        translator.translate(&locale("fr"), "messages.greeting", [("name", "Ada")]),
        "Bonjour, Ada !"
    );
    // lang/fr/pages.json
    assert_eq!(translator.translate(&locale("fr"), "pages.about", ()), "À propos");
}

#[test]
fn only_the_named_locales_and_groups_are_read() {
    let mut catalog = Catalog::new();
    catalog.add_embedded(embedded(), &["en"], &["messages", "nav"]).unwrap();
    let translator = Translator::builder().catalog(catalog).build();

    assert_eq!(translator.locales().iter().map(Locale::tag).collect::<Vec<_>>(), ["en"]);
    assert!(translator.has(&locale("en"), "messages.greeting"));
    assert!(
        !translator.has(&locale("en"), "pages.about"),
        "the `pages` group was not named"
    );
    // `fr` was not named, so it was not read: it gets English through the fallback, not "Accueil".
    assert_eq!(translator.translate(&locale("fr"), "nav.home", ()), "Home");
}

#[test]
fn a_locale_or_group_that_is_not_embedded_is_skipped_quietly() {
    let mut catalog = Catalog::new();
    catalog
        .add_embedded(embedded(), &["en", "xx"], &["messages", "nothing"])
        .unwrap();
    let translator = Translator::builder().catalog(catalog).build();

    assert_eq!(
        translator.translate(&locale("en"), "messages.greeting", [("name", "Bo")]),
        "Hello, Bo!"
    );
}

#[test]
fn a_bad_locale_tag_is_an_error() {
    let mut catalog = Catalog::new();

    catalog.add_embedded(embedded(), &["not a locale!"], &[]).unwrap_err();
}

#[test]
fn an_embedded_layer_sits_under_the_one_added_after_it() {
    let mut package = Catalog::new();
    package.add_embedded(embedded(), &["en"], &["messages"]).unwrap();
    let mut application = Catalog::new();
    application
        .add_json(&locale("en"), Some("messages"), r#"{"greeting": "Howdy, :name!"}"#)
        .unwrap();
    package.append(application);
    let translator = Translator::builder().catalog(package).build();

    assert_eq!(
        translator.translate(&locale("en"), "messages.greeting", [("name", "Ada")]),
        "Howdy, Ada!"
    );
    assert_eq!(
        translator.translate(&locale("en"), "messages.farewell", [("name", "ada")]),
        "Goodbye, Ada.",
        "the package's other keys stay"
    );
}

#[test]
fn a_group_in_an_embedded_locales_own_file_is_refused() {
    let mut catalog = Catalog::new();
    let error = catalog
        .add_embedded(laravel::embed!("tests/fixtures/flat-group"), &["en"], &[])
        .map(|_| ())
        .expect_err("lang/en.json may not hold a group");

    assert!(error.to_string().contains("`nav` is a group"), "{error}");
}
