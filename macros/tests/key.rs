use laravel_rust_localization_macros::key;

#[test]
fn a_key_every_language_translates_is_its_text() {
    assert_eq!(key!("app.profile.saved", lang = "tests/lang"), "app.profile.saved");
    assert_eq!(key!("Welcome", lang = "tests/lang"), "Welcome");
}
