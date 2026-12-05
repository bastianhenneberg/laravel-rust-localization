//! The `key!` macro of [`laravel-rust-localization`](https://docs.rs/laravel-rust-localization). Use it
//! through that crate's `macros` feature.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro::TokenStream;
use quote::quote;
use serde_json::Value;
use syn::parse::{Parse, ParseStream};
use syn::{LitStr, Token};

/// A translation key, checked against the language files when the application is built.
///
/// `key!("app.profile.saved")` is the text `"app.profile.saved"`. The build fails when a language
/// under the application's `lang/` directory doesn't translate it, so a misspelled key, or a text
/// that only one language has, never reaches a page. Give another directory, relative to the
/// crate, as a second argument: `key!("app.profile.saved", lang = "resources/lang")`.
///
/// The directory is read as the package reads it: `lang/<locale>.json` holds keys as they are,
/// `lang/<locale>/<group>.json` puts `<group>.` in front of them, and nested objects become dotted
/// keys. A change to a file rebuilds the code that names one of its keys; a new file doesn't,
/// since Rust can't watch a directory, so build again after adding a language. A regional locale
/// such as `de-AT` may leave out what its language, `de`, translates, as it falls back to it.
///
/// ```compile_fail
/// // No language has this key.
/// let _ = laravel_rust_localization_macros::key!("app.nothing.here", lang = "tests/lang");
/// ```
///
/// ```compile_fail
/// // Only English has this one.
/// let _ = laravel_rust_localization_macros::key!("app.only_english", lang = "tests/lang");
/// ```
#[proc_macro]
pub fn key(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as Input);

    match check(&input) {
        Ok(files) => {
            let key = &input.key;
            let files = files.iter().map(|file| file.to_string_lossy().into_owned());
            quote! {{
                #(const _: &[u8] = ::core::include_bytes!(#files);)*
                #key
            }}
            .into()
        }
        Err(message) => syn::Error::new(input.key.span(), message).to_compile_error().into(),
    }
}

/// `"key"`, optionally followed by `, lang = "directory"`.
struct Input {
    key: LitStr,
    lang: Option<LitStr>,
}

impl Parse for Input {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let key: LitStr = input.parse()?;
        let mut lang = None;
        if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let name: syn::Ident = input.parse()?;
            if name != "lang" {
                return Err(syn::Error::new(name.span(), "expected `lang = \"directory\"`"));
            }
            input.parse::<Token![=]>()?;
            lang = Some(input.parse()?);
            input.parse::<Option<Token![,]>>()?;
        }

        Ok(Self { key, lang })
    }
}

/// The files that were read, when every locale translates the key; otherwise what is wrong.
fn check(input: &Input) -> Result<Vec<PathBuf>, String> {
    let crate_root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").map_err(|error| error.to_string())?);
    let directory = crate_root.join(input.lang.as_ref().map_or_else(|| "lang".to_owned(), LitStr::value));

    translated_everywhere(&directory, &input.key.value())
}

fn translated_everywhere(directory: &Path, key: &str) -> Result<Vec<PathBuf>, String> {
    let locales = read(directory)?;
    if locales.is_empty() {
        return Err(format!("{} has no translation files", directory.display()));
    }
    let has_key = |name: &str| {
        locales
            .get(name)
            .is_some_and(|locale| locale.keys.iter().any(|each| each == key))
    };
    // As at runtime, `de-AT` without the key falls back to `de`.
    let missing: Vec<&str> = locales
        .keys()
        .filter(|name| !parents(name).any(has_key))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "`{key}` has no translation in {} under {}",
            missing.join(", "),
            directory.display()
        ));
    }

    Ok(locales.into_values().flat_map(|locale| locale.files).collect())
}

/// A locale's name and those of its parents, most specific first: `zh-Hant-TW`, `zh-Hant`, `zh`.
fn parents(name: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(name), |name| name.rfind(['-', '_']).map(|end| &name[..end]))
}

/// What one locale's files hold.
#[derive(Default)]
struct Locale {
    keys: Vec<String>,
    files: Vec<PathBuf>,
}

/// The keys of each locale in a `lang` directory, by the locale's name.
fn read(directory: &Path) -> Result<BTreeMap<String, Locale>, String> {
    let mut locales: BTreeMap<String, Locale> = BTreeMap::new();
    for (path, is_dir) in entries(directory)? {
        // As the package reads them: `en.bak/`, `en.old.json` and `.git/` are not locales.
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') || (is_dir && name.contains(['.', '@'])) {
            continue;
        }

        if is_dir {
            for (file, _) in entries(&path)? {
                if let Some(group) = json_stem(&file) {
                    let locale = locales.entry(name.to_owned()).or_default();
                    add_file(locale, Some(&group), &file)?;
                }
            }
        } else if let Some(stem) = json_stem(&path)
            && !stem.contains(['.', '@'])
        {
            add_file(locales.entry(stem).or_default(), None, &path)?;
        }
    }

    Ok(locales)
}

fn entries(directory: &Path) -> Result<Vec<(PathBuf, bool)>, String> {
    let cannot = |error: std::io::Error| format!("cannot read {}: {error}", directory.display());
    fs::read_dir(directory)
        .map_err(cannot)?
        .map(|entry| {
            let entry = entry.map_err(cannot)?;
            Ok((entry.path(), entry.file_type().map_err(cannot)?.is_dir()))
        })
        .collect()
}

fn json_stem(path: &Path) -> Option<String> {
    (path.extension()? == "json").then(|| path.file_stem()?.to_str().map(str::to_owned))?
}

fn add_file(locale: &mut Locale, group: Option<&str>, path: &Path) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;

    flatten(&mut locale.keys, group.unwrap_or_default(), &value);
    locale.files.push(path.to_owned());

    Ok(())
}

fn flatten(keys: &mut Vec<String>, prefix: &str, value: &Value) {
    match value {
        Value::String(_) => keys.push(prefix.to_owned()),
        Value::Object(group) if is_plural(group) => keys.push(prefix.to_owned()),
        Value::Object(group) => {
            for (name, value) in group {
                let key = if prefix.is_empty() {
                    name.clone()
                } else {
                    format!("{prefix}.{name}")
                };
                flatten(keys, &key, value);
            }
        }
        _ => {}
    }
}

/// A plural message, such as `{"one": ":count role", "other": ":count roles"}`, is one key, as the
/// package reads it: every value is a text, and every name a plural form or an exact `=N`.
fn is_plural(group: &serde_json::Map<String, Value>) -> bool {
    const FORMS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

    group.values().all(Value::is_string)
        && group
            .keys()
            .all(|name| name.starts_with('=') || FORMS.contains(&name.as_str()))
        && group.keys().any(|name| FORMS.contains(&name.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lang() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lang")
    }

    #[test]
    fn a_key_every_language_has_passes_and_names_the_files_it_read() {
        let files = translated_everywhere(&lang(), "app.profile.saved").unwrap();

        assert_eq!(files.len(), 4, "{files:?}");
    }

    #[test]
    fn a_key_a_language_lacks_names_that_language() {
        let error = translated_everywhere(&lang(), "app.only_english").unwrap_err();

        assert!(
            error.starts_with("`app.only_english` has no translation in de under "),
            "{error}"
        );
    }

    #[test]
    fn a_plural_message_is_one_key() {
        assert_eq!(translated_everywhere(&lang(), "app.roles").unwrap().len(), 4);

        let error = translated_everywhere(&lang(), "app.roles.one").unwrap_err();
        assert!(
            error.starts_with("`app.roles.one` has no translation in de, en"),
            "{error}"
        );
    }

    #[test]
    fn an_unknown_key_names_every_language() {
        let error = translated_everywhere(&lang(), "app.nothing").unwrap_err();

        assert!(
            error.starts_with("`app.nothing` has no translation in de, en under "),
            "{error}"
        );
    }

    #[test]
    fn backups_and_hidden_folders_are_not_languages() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/backups");

        assert_eq!(translated_everywhere(&directory, "app.hi").unwrap().len(), 1);
    }

    #[test]
    fn a_regional_locale_falls_back_to_its_language() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/regional");

        assert_eq!(translated_everywhere(&directory, "app.hi").unwrap().len(), 2);
        let error = translated_everywhere(&directory, "app.only_austrian").unwrap_err();
        assert!(
            error.starts_with("`app.only_austrian` has no translation in de under "),
            "{error}"
        );
    }

    #[test]
    fn a_directory_without_translations_is_an_error() {
        let error = translated_everywhere(Path::new("/definitely/not/here"), "a").unwrap_err();

        assert!(error.starts_with("cannot read /definitely/not/here"), "{error}");
    }
}
