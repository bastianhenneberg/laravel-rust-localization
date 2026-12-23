use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use laravel::embed::Embedded;
use serde_json::Value;

use crate::error::{LocalizationError, Result};
use crate::locale::Locale;
use crate::plural::{Message, Plural};

/// The biggest translation file that is read. A translation file is text a person wrote; this only
/// stops a mistake, such as pointing at a data dump, from filling memory.
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;

/// One source of translations: a directory, an embedded folder, or a piece of JSON.
type Layer = HashMap<Locale, HashMap<String, Message>>;

/// The translations of an application, by locale and key.
///
/// A catalog is built from layers. A key found in a later layer replaces the same key in an earlier
/// one, so an application's files override a package's. Add layers with
/// [`add_directory`](Self::add_directory), [`add_set`](Self::add_set),
/// [`add_embedded`](Self::add_embedded), and [`add_json`](Self::add_json).
///
/// # File layout
///
/// ```text
/// lang/
///   en.json                 {"Welcome": "Welcome"}                             key: Welcome
///   en/
///     messages.json         {"greeting": "Hello, :name!"}                      key: messages.greeting
///     validation.json       {"required": "The :attribute field is required."}  key: validation.required
///   fr.json
///   fr/
///     messages.json
/// ```
///
/// `lang/en.json` holds keys as they are, with texts and plural messages only: Laravel for Rust reads that file itself
/// and refuses to start on a group in it. `lang/en/messages.json` holds the `messages` group, so its keys get a
/// `messages.` prefix, and may nest groups, which become dotted keys.
///
/// # Plural messages
///
/// A message that depends on a number has one text for each plural form of its language, as CLDR
/// names them (`zero`, `one`, `two`, `few`, `many`, `other`), and may add texts for exact numbers:
///
/// ```json
/// {"roles": {"=0": "No roles", "one": ":count role", "other": ":count roles"}}
/// ```
///
/// An object whose names are all plural forms or exact numbers, with texts as values, is a plural
/// message; any other object is a group. Each language must give exactly the forms it uses:
/// English and German `one` and `other`, Polish `one`, `few`, `many` and `other`. A missing form,
/// or one the language doesn't use, is an error that names the file, the key, the language and the
/// form, so it is found when the translations are loaded rather than on a page.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    layers: Vec<Layer>,
}

/// The framework's validation messages in English, which the validation translator also reads its templates from.
pub(crate) const ENGLISH_VALIDATION: &str = include_str!("../resources/lang/en/validation.json");

/// The translations that ship with this package: validation messages in English and German. They are compiled in,
/// and this crate's tests load them, so reading them can't fail.
const BUNDLED: &[(&str, &str)] = &[
    ("en", ENGLISH_VALIDATION),
    ("de", include_str!("../resources/lang/de/validation.json")),
];

impl Catalog {
    /// An empty catalog.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A catalog with the translations that ship with this package: the framework's validation
    /// messages in English and German, under the `validation.` prefix.
    ///
    /// # Errors
    ///
    /// Never in practice: this crate's tests load the bundled files.
    pub fn bundled() -> Result<Self> {
        let mut catalog = Self::new();
        let mut layer = Layer::new();
        for (tag, json) in BUNDLED {
            let path = Path::new(tag);
            let value = parse_bytes(json.as_bytes(), path)?;
            flatten_into(&mut layer, &Locale::parse(tag)?, Some("validation"), &value, path)?;
        }
        catalog.layers.push(layer);

        Ok(catalog)
    }

    /// Adds the translations in a `lang` directory as a new layer on top of the existing ones. A
    /// directory that doesn't exist adds nothing.
    ///
    /// # Errors
    ///
    /// [`LocalizationError::Io`] when the directory or a file can't be read, and
    /// [`LocalizationError::InvalidFile`] when a file isn't valid JSON or isn't a translation file.
    pub fn add_directory(&mut self, path: impl AsRef<Path>) -> Result<&mut Self> {
        let path = path.as_ref();
        if !path.is_dir() {
            return Ok(self);
        }

        let mut layer = Layer::new();
        for entry in sorted_entries(path)? {
            let name = entry.file_name().to_string_lossy().into_owned();
            let entry_path = entry.path();

            if entry_path.is_dir() {
                // lang/en/messages.json: the `messages` group of `en`.
                let Some(locale) = locale_named(&name) else { continue };
                load_groups(&mut layer, &locale, &entry_path)?;
            } else if let Some(stem) = json_stem(&entry_path) {
                // lang/en.json: the keys of `en`, as they are.
                let Some(locale) = locale_named(&stem) else { continue };
                load_file(&mut layer, &locale, None, &entry_path)?;
            }
        }
        self.layers.push(layer);

        Ok(self)
    }

    /// Adds a text set of a `lang` directory as a new layer: the groups in `<locale>/<set>/`, such
    /// as `lang/en/notes/app.json`, under the same keys a group directly in `<locale>/` has. So a
    /// set can add to any group, and a part of an application brings its texts along with it. A set
    /// that doesn't exist adds nothing.
    ///
    /// # Errors
    ///
    /// [`LocalizationError::Io`] when a folder or file can't be read, and
    /// [`LocalizationError::InvalidFile`] when a file isn't valid JSON or isn't a translation file.
    pub fn add_set(&mut self, path: impl AsRef<Path>, set: &str) -> Result<&mut Self> {
        let path = path.as_ref();
        if !path.is_dir() {
            return Ok(self);
        }

        let mut layer = Layer::new();
        for (locale, folder) in set_folders(path, set)? {
            load_groups(&mut layer, &locale, &folder)?;
        }
        self.layers.push(layer);

        Ok(self)
    }

    /// Adds translations embedded in the binary with `laravel::embed!`, such as a package's
    /// `lang` folder, as a new layer.
    ///
    /// Embedded folders can't be listed, so name what to look for: for each locale, it reads
    /// `<locale>.json` and `<locale>/<group>.json` for each group that exists.
    ///
    /// # Errors
    ///
    /// [`LocalizationError::InvalidFile`] when a file isn't valid.
    pub fn add_embedded(&mut self, embedded: Embedded, locales: &[&str], groups: &[&str]) -> Result<&mut Self> {
        let mut layer = Layer::new();
        for tag in locales {
            let locale = Locale::parse(tag)?;
            let mut files = vec![(format!("{tag}.json"), None)];
            files.extend(groups.iter().map(|group| (format!("{tag}/{group}.json"), Some(*group))));

            for (path, group) in files {
                let Some(bytes) = embedded.get(&path) else { continue };
                let value = parse_bytes(bytes, Path::new(&path))?;
                if group.is_none() {
                    refuse_groups(&value, &locale, Path::new(&path))?;
                }
                flatten_into(&mut layer, &locale, group, &value, Path::new(&path))?;
            }
        }
        self.layers.push(layer);

        Ok(self)
    }

    /// Adds one piece of JSON for a locale as a new layer. With a `group`, its keys get that
    /// group's prefix, as `lang/<locale>/<group>.json` does.
    ///
    /// # Errors
    ///
    /// [`LocalizationError::InvalidFile`] when the text isn't valid JSON or isn't a translation
    /// file.
    pub fn add_json(&mut self, locale: &Locale, group: Option<&str>, json: &str) -> Result<&mut Self> {
        let source = Path::new("<json>");
        let value = serde_json::from_str(json).map_err(|error| LocalizationError::InvalidFile {
            path: source.to_owned(),
            message: error.to_string(),
        })?;
        let mut layer = Layer::new();
        flatten_into(&mut layer, locale, group, &value, source)?;
        self.layers.push(layer);

        Ok(self)
    }

    /// Puts another catalog's layers on top of this one's.
    pub fn append(&mut self, other: Self) -> &mut Self {
        self.layers.extend(other.layers);
        self
    }

    /// The text for a key in exactly this locale, from the topmost layer that has it.
    pub(crate) fn find(&self, locale: &Locale, key: &str) -> Option<&Message> {
        self.layers.iter().rev().find_map(|layer| layer.get(locale)?.get(key))
    }

    /// The first of several keys that exists in exactly this locale, checking the topmost layer for
    /// all of them before the next layer, so an application's file beats a bundled one whichever
    /// key it used.
    pub(crate) fn find_first(&self, locale: &Locale, keys: &[String]) -> Option<&str> {
        self.layers.iter().rev().find_map(|layer| {
            let texts = layer.get(locale)?;
            keys.iter().find_map(|key| texts.get(key)).map(Message::text)
        })
    }

    /// Every locale with at least one translation.
    #[must_use]
    pub fn locales(&self) -> BTreeSet<Locale> {
        self.layers.iter().flat_map(|layer| layer.keys().cloned()).collect()
    }

    /// Every key translated into exactly this locale, with its message from the topmost layer.
    pub(crate) fn entries(&self, locale: &Locale) -> HashMap<&str, &Message> {
        let mut entries = HashMap::new();
        for layer in &self.layers {
            if let Some(texts) = layer.get(locale) {
                entries.extend(texts.iter().map(|(key, message)| (key.as_str(), message)));
            }
        }

        entries
    }
}

/// The locale a file or folder is named after. The name must be only a locale: `en.old.json` and
/// `en.bak/` are backups, not the English files, and must not override them.
fn locale_named(name: &str) -> Option<Locale> {
    if name.contains(['.', '@']) {
        return None;
    }

    Locale::parse(name).ok()
}

/// The folders of a text set in a `lang` directory, one for each locale that has it.
pub(crate) fn set_folders(path: &Path, set: &str) -> Result<Vec<(Locale, PathBuf)>> {
    let mut folders = Vec::new();
    for entry in sorted_entries(path)? {
        let Some(locale) = locale_named(&entry.file_name().to_string_lossy()) else {
            continue;
        };
        let folder = entry.path().join(set);
        if folder.is_dir() {
            folders.push((locale, folder));
        }
    }

    Ok(folders)
}

fn sorted_entries(path: &Path) -> Result<Vec<fs::DirEntry>> {
    let io = |source| LocalizationError::Io {
        path: path.to_owned(),
        source,
    };
    let mut entries = fs::read_dir(path)
        .map_err(io)?
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(io)?;
    entries.sort_by_key(fs::DirEntry::file_name);

    Ok(entries)
}

/// The name of a `.json` file without its extension.
fn json_stem(path: &Path) -> Option<String> {
    (path.is_file() && path.extension().is_some_and(|extension| extension == "json"))
        .then(|| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
        .flatten()
}

/// Loads each `<group>.json` in `folder` as the group of that name, in the order of their names.
fn load_groups(layer: &mut Layer, locale: &Locale, folder: &Path) -> Result<()> {
    for file in sorted_entries(folder)? {
        let path = file.path();
        if let Some(group) = json_stem(&path) {
            load_file(layer, locale, Some(&group), &path)?;
        }
    }

    Ok(())
}

fn load_file(layer: &mut Layer, locale: &Locale, group: Option<&str>, path: &Path) -> Result<()> {
    let io = |source| LocalizationError::Io {
        path: path.to_owned(),
        source,
    };
    if fs::metadata(path).map_err(io)?.len() > MAX_FILE_BYTES {
        return Err(LocalizationError::InvalidFile {
            path: path.to_owned(),
            message: format!("larger than {MAX_FILE_BYTES} bytes"),
        });
    }
    let bytes = fs::read(path).map_err(io)?;
    let value = parse_bytes(&bytes, path)?;
    if group.is_none() {
        refuse_groups(&value, locale, path)?;
    }

    flatten_into(layer, locale, group, &value, path)
}

/// Refuses a group in a `<locale>.json`, a file Laravel for Rust reads itself and allows only texts and plural
/// messages in. It would stop the application at startup with a plural form named after the group's first key, so
/// this names the group and where it goes instead.
fn refuse_groups(value: &Value, locale: &Locale, path: &Path) -> Result<()> {
    let Value::Object(root) = value else { return Ok(()) };
    let group = root.iter().find(|(_, value)| match value {
        Value::Object(object) => Plural::read(object, locale).is_none(),
        _ => false,
    });
    match group {
        Some((name, _)) => Err(LocalizationError::InvalidFile {
            path: path.to_owned(),
            message: format!(
                "`{name}` is a group, which a `<locale>.json` can't hold: Laravel for Rust reads that file itself and \
                 allows only texts and plural messages in it. Move the group to `{}/{name}.json`",
                locale.tag()
            ),
        }),
        None => Ok(()),
    }
}

fn parse_bytes(bytes: &[u8], path: &Path) -> Result<Value> {
    serde_json::from_slice(bytes).map_err(|error| LocalizationError::InvalidFile {
        path: path.to_owned(),
        message: error.to_string(),
    })
}

/// Adds a translation file's texts to a layer, turning nested groups into dotted keys.
fn flatten_into(layer: &mut Layer, locale: &Locale, group: Option<&str>, value: &Value, path: &Path) -> Result<()> {
    let Value::Object(root) = value else {
        return Err(LocalizationError::InvalidFile {
            path: path.to_owned(),
            message: "a translation file must be a JSON object".into(),
        });
    };

    let texts = layer.entry(locale.clone()).or_default();
    let prefix = group.map_or_else(String::new, str::to_owned);
    for (key, value) in root {
        flatten(texts, locale, &join(&prefix, key), value, path)?;
    }

    Ok(())
}

fn join(prefix: &str, key: &str) -> String {
    if prefix.is_empty() {
        key.to_owned()
    } else {
        format!("{prefix}.{key}")
    }
}

fn flatten(texts: &mut HashMap<String, Message>, locale: &Locale, key: &str, value: &Value, path: &Path) -> Result<()> {
    let invalid = |message: String| LocalizationError::InvalidFile {
        path: path.to_owned(),
        message,
    };
    match value {
        Value::String(text) => {
            texts.insert(key.to_owned(), Message::Text(text.clone()));
            Ok(())
        }
        Value::Object(group) => {
            if let Some(plural) = Plural::read(group, locale) {
                let plural = plural.map_err(|problem| invalid(format!("`{key}` in {} {problem}", locale.tag())))?;
                texts.insert(key.to_owned(), Message::Plural(Box::new(plural)));
                return Ok(());
            }
            for (name, value) in group {
                flatten(texts, locale, &join(key, name), value, path)?;
            }
            Ok(())
        }
        _ => Err(invalid(format!("`{key}` must be text or a group of texts"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locale(tag: &str) -> Locale {
        Locale::parse(tag).unwrap()
    }

    fn text(catalog: &Catalog, tag: &str, key: &str) -> Option<String> {
        catalog.find(&locale(tag), key).map(|message| message.text().to_owned())
    }

    #[test]
    fn nested_groups_become_dotted_keys() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(
                &locale("en"),
                None,
                r#"{"Welcome": "Hi", "nav": {"home": "Home", "deep": {"x": "X"}}}"#,
            )
            .unwrap();

        assert_eq!(text(&catalog, "en", "Welcome").as_deref(), Some("Hi"));
        assert_eq!(text(&catalog, "en", "nav.home").as_deref(), Some("Home"));
        assert_eq!(text(&catalog, "en", "nav.deep.x").as_deref(), Some("X"));
        assert_eq!(text(&catalog, "en", "nav"), None, "a group is not a message");
    }

    #[test]
    fn a_group_prefixes_its_keys() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(
                &locale("en"),
                Some("messages"),
                r#"{"greeting": "Hello", "a": {"b": "c"}}"#,
            )
            .unwrap();

        assert_eq!(text(&catalog, "en", "messages.greeting").as_deref(), Some("Hello"));
        assert_eq!(text(&catalog, "en", "messages.a.b").as_deref(), Some("c"));
        assert_eq!(text(&catalog, "en", "greeting"), None);
    }

    #[test]
    fn later_layers_override_earlier_ones_key_by_key() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(&locale("en"), None, r#"{"a": "package a", "b": "package b"}"#)
            .unwrap();
        catalog.add_json(&locale("en"), None, r#"{"a": "app a"}"#).unwrap();

        assert_eq!(text(&catalog, "en", "a").as_deref(), Some("app a"));
        assert_eq!(text(&catalog, "en", "b").as_deref(), Some("package b"));
    }

    #[test]
    fn locales_are_kept_apart() {
        let mut catalog = Catalog::new();
        catalog.add_json(&locale("en"), None, r#"{"hi": "Hello"}"#).unwrap();
        catalog.add_json(&locale("fr"), None, r#"{"hi": "Bonjour"}"#).unwrap();
        catalog.add_json(&locale("fr-CA"), None, r#"{"hi": "Allo"}"#).unwrap();

        assert_eq!(text(&catalog, "fr", "hi").as_deref(), Some("Bonjour"));
        assert_eq!(text(&catalog, "fr-CA", "hi").as_deref(), Some("Allo"));
        assert_eq!(
            catalog.locales().into_iter().map(|l| l.tag()).collect::<Vec<_>>(),
            ["en", "fr", "fr-CA"]
        );
    }

    #[test]
    fn invalid_files_say_what_is_wrong() {
        let mut catalog = Catalog::new();
        let mut error = |json: &str| catalog.add_json(&locale("en"), None, json).unwrap_err().to_string();

        assert!(error("{not json").contains("invalid translation file"));
        assert!(error(r#"["a"]"#).contains("must be a JSON object"));
        assert!(error(r#"{"count": 5}"#).contains("`count` must be text or a group of texts"));
        assert!(error(r#"{"group": {"inner": true}}"#).contains("`group.inner` must be text"));
        assert!(error(r#"{"x": null}"#).contains("`x` must be text"));
        assert!(error(r#"{"x": ["a"]}"#).contains("`x` must be text"));
    }

    #[test]
    fn an_empty_group_adds_nothing_and_is_not_an_error() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(&locale("en"), None, r#"{"empty": {}, "a": "b"}"#)
            .unwrap();

        assert_eq!(text(&catalog, "en", "a").as_deref(), Some("b"));
        assert_eq!(text(&catalog, "en", "empty"), None);
    }

    #[test]
    fn a_backup_file_does_not_override_the_real_one() {
        let directory = std::env::temp_dir().join(format!("laravel-rust-localization-backup-{}", std::process::id()));
        std::fs::create_dir_all(directory.join("en.bak")).unwrap();
        std::fs::write(directory.join("en.json"), r#"{"hi": "real"}"#).unwrap();
        std::fs::write(directory.join("en.old.json"), r#"{"hi": "stale"}"#).unwrap();
        std::fs::write(directory.join("en.bak").join("messages.json"), r#"{"hi": "stale"}"#).unwrap();
        std::fs::write(directory.join("README.json"), r#"{"hi": "not a locale"}"#).unwrap();

        let mut catalog = Catalog::new();
        catalog.add_directory(&directory).unwrap();
        let _ = std::fs::remove_dir_all(&directory);

        assert_eq!(text(&catalog, "en", "hi").as_deref(), Some("real"));
        assert_eq!(catalog.locales().len(), 1, "only `en`: {:?}", catalog.locales());
    }

    #[test]
    fn a_missing_directory_adds_nothing() {
        let mut catalog = Catalog::new();
        catalog.add_directory("/definitely/not/a/real/lang/directory").unwrap();

        assert!(catalog.locales().is_empty());
    }

    #[test]
    fn the_bundled_translations_load_in_english_and_german() {
        let catalog = Catalog::bundled().unwrap();

        assert_eq!(
            catalog.locales().into_iter().map(|l| l.tag()).collect::<Vec<_>>(),
            ["de", "en"]
        );
        assert_eq!(
            text(&catalog, "en", "validation.required").as_deref(),
            Some("The :attribute field is required.")
        );
        assert!(
            text(&catalog, "de", "validation.confirmed")
                .unwrap()
                .contains("Bestätigung")
        );
    }

    #[test]
    fn the_bundled_languages_have_the_same_keys() {
        let catalog = Catalog::bundled().unwrap();
        let keys = |tag: &str| {
            let mut keys: Vec<&str> = catalog.entries(&locale(tag)).into_keys().collect();
            keys.sort_unstable();
            keys
        };

        assert_eq!(keys("de"), keys("en"));
    }
}
