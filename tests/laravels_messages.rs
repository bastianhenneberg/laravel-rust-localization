//! `lang/de.json` translates every message Laravel answers with itself, word for word: a framework release that adds or
//! rewords one fails here.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use laravel::testing::prelude::*;
use serde_json::{Map, Value};

fn texts(json: &str) -> BTreeSet<String> {
    let texts: Map<String, Value> = serde_json::from_str(json).expect("a JSON object");

    texts.into_iter().map(|(text, _)| text).collect()
}

#[laravel::test]
async fn every_message_of_the_framework_is_translated_into_german() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("published");
    let _ = fs::remove_dir_all(&base);
    let app = Application::configure().for_testing(&base).create();

    app.command("lang:publish de").await.assert_successful();

    let published = texts(&fs::read_to_string(base.join("lang/de.json")).expect("the command wrote it"));
    assert!(published.contains("The :attribute field is required."));
    assert_eq!(texts(include_str!("../lang/de.json")), published);
}

#[test]
fn a_translation_keeps_the_placeholders_of_its_text() {
    let placeholders = |text: &str| -> BTreeSet<String> {
        text.split(':')
            .skip(1)
            .map(|rest| rest.chars().take_while(char::is_ascii_lowercase).collect::<String>())
            .filter(|name| !name.is_empty())
            .collect()
    };
    let german: Map<String, Value> = serde_json::from_str(include_str!("../lang/de.json")).unwrap();

    for (text, translation) in german {
        let translation = translation.get("other").unwrap_or(&translation).as_str().unwrap();

        assert_eq!(placeholders(translation), placeholders(&text), "{text}");
    }
}
