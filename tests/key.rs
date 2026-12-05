#![cfg(feature = "macros")]

use laravel_rust_localization::{Catalog, Locale, Translator, key};

#[test]
fn a_checked_key_translates_like_any_other() {
    let mut catalog = Catalog::new();
    catalog
        .add_directory(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app-lang"))
        .unwrap();
    let translator = Translator::builder().catalog(catalog).build();

    let title = key!("messages.title", lang = "tests/fixtures/app-lang");

    assert_eq!(
        translator.translate(&Locale::parse("de").unwrap(), title, ()),
        "Kontakt"
    );
}
