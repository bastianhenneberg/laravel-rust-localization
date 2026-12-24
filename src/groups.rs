//! Translation groups, `lang/<locale>/<group>.json`, as this package read them before 0.9.
//!
//! The framework knows only `lang/<locale>.json` by the English text. While an application moves its texts there, its
//! groups are handed to the framework under their dotted keys, so `lang::get!("messages.welcome")` finds them.
//!
//! Remove this module, [`LocalizationConfig::sets`](crate::LocalizationConfig::sets) and
//! [`include`](crate::LocalizationConfig::include) in 1.0, or as soon as no application has groups left.

use std::path::Path;

use laravel::embed::Embedded;
use serde_json::{Map, Value};

use crate::error::{LocalizationError, Result};
use crate::files::{Translations, entries, json_name, locale_named, read_object};

/// Reads the groups of every locale, and those of the included text sets, `lang/<locale>/<set>/<group>.json`, whose
/// texts replace the same key of a group.
pub(crate) fn read(lang: &Path, sets: &[String]) -> Result<Translations> {
    let mut translations = Translations::new();
    for folder in entries(lang)?.into_iter().filter(|path| path.is_dir()) {
        let Some(locale) = folder.file_name().and_then(|name| locale_named(name.to_str()?)) else {
            continue;
        };
        let folders = std::iter::once(folder.clone()).chain(sets.iter().map(|set| folder.join(set)));
        for path in folders
            .map(|folder| entries(&folder))
            .collect::<Result<Vec<_>>>()?
            .concat()
        {
            if let Some(group) = json_name(&path) {
                let texts = translations.entry(locale.clone()).or_default();
                add_group(texts, group, read_object(&path)?, &path)?;
            }
        }
    }

    Ok(translations)
}

/// What is wrong with an included text set: a name that isn't a plain folder name, which could reach outside the
/// translation directory, or a set no locale has, such as a misspelled one.
pub(crate) fn set_problem(lang: &Path, set: &str) -> Result<Option<String>> {
    if set.is_empty() || set.starts_with('.') || set.contains(['/', '\\']) {
        return Ok(Some(format!(
            "the text set `{set}` is not a folder name, such as `notes`"
        )));
    }
    if entries(lang)?.iter().any(|folder| folder.join(set).is_dir()) {
        return Ok(None);
    }

    Ok(Some(format!(
        "the text set `{set}` is included, but no `lang/<locale>/{set}` exists"
    )))
}

/// The groups as a package's translations, which the framework reads before the application's own files.
pub(crate) fn embedded(groups: &Translations) -> Embedded {
    let mut files: Vec<(&'static str, &'static [u8])> = groups
        .iter()
        .map(|(locale, texts)| {
            let json = Value::Object(texts.clone()).to_string();

            (&*format!("{}.json", locale.tag()).leak(), &*json.into_bytes().leak())
        })
        .collect();
    // `Embedded` looks files up by binary search.
    files.sort_unstable_by_key(|(name, _)| *name);

    // The texts live as long as the application, as those the binary brings do. The directory only names them in the
    // framework's errors.
    Embedded::__new("lang/<locale>/<group>.json as", files.leak())
}

/// Adds a group's texts under dotted keys: `{"menu": {"home": "Home"}}` in `nav.json` is `nav.menu.home`.
fn add_group(texts: &mut Map<String, Value>, prefix: &str, group: Map<String, Value>, path: &Path) -> Result<()> {
    for (name, value) in group {
        let key = format!("{prefix}.{name}");
        match value {
            Value::Object(group) if !is_plural(&group) => add_group(texts, &key, group, path)?,
            Value::String(_) | Value::Object(_) => {
                texts.insert(key, value);
            }
            _ => {
                return Err(LocalizationError::InvalidFile {
                    path: path.to_owned(),
                    message: format!("`{key}` must be text or a group of texts"),
                });
            }
        }
    }

    Ok(())
}

/// Whether an object holds the forms of one plural text, such as `one` and `other` or `=0`, rather than a group.
fn is_plural(object: &Map<String, Value>) -> bool {
    !object.is_empty()
        && object.iter().all(|(name, value)| {
            let is_form = matches!(&**name, "zero" | "one" | "two" | "few" | "many" | "other") || name.starts_with('=');

            is_form && value.is_string()
        })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn nested_groups_become_dotted_keys_and_plural_texts_stay_whole() {
        let Value::Object(group) = json!({
            "title": "Contact",
            "menu": { "home": "Home" },
            "roles": { "=0": "No roles", "one": ":count role", "other": ":count roles" },
        }) else {
            unreachable!("an object")
        };
        let mut texts = Map::new();

        add_group(&mut texts, "nav", group, Path::new("nav.json")).unwrap();

        assert_eq!(
            Value::Object(texts),
            json!({
                "nav.title": "Contact",
                "nav.menu.home": "Home",
                "nav.roles": { "=0": "No roles", "one": ":count role", "other": ":count roles" },
            })
        );
    }

    #[test]
    fn a_value_that_is_no_text_is_named_with_its_file() {
        let Value::Object(group) = json!({ "menu": { "size": 3 } }) else {
            unreachable!("an object")
        };

        let error = add_group(&mut Map::new(), "nav", group, Path::new("lang/en/nav.json")).unwrap_err();

        assert_eq!(
            error.to_string(),
            "invalid translation file lang/en/nav.json: `nav.menu.size` must be text or a group of texts"
        );
    }
}
