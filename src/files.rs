//! The application's translation files, read for what the framework doesn't tell: which locales there are, and the
//! texts for the pages.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::error::{LocalizationError, Result};
use crate::locale::Locale;

/// The translations of each locale, by their English text.
pub(crate) type Translations = BTreeMap<Locale, Map<String, Value>>;

/// Reads every `<locale>.json` in `lang`. A missing directory has none.
pub(crate) fn read(lang: &Path) -> Result<Translations> {
    let mut translations = Translations::new();
    for path in entries(lang)? {
        if let Some(locale) = json_name(&path).and_then(locale_named) {
            translations.entry(locale).or_default().extend(read_object(&path)?);
        }
    }

    Ok(translations)
}

/// What is in `directory`, sorted by name, or nothing when it doesn't exist.
pub(crate) fn entries(directory: &Path) -> Result<Vec<PathBuf>> {
    let unreadable = |source| LocalizationError::Io {
        path: directory.to_owned(),
        source,
    };
    let entries = match fs::read_dir(directory) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.map_err(unreadable)?,
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(unreadable)?;
    paths.sort_unstable();

    Ok(paths)
}

/// The name of a `.json` file without its extension.
pub(crate) fn json_name(path: &Path) -> Option<&str> {
    path.file_name()?
        .to_str()?
        .strip_suffix(".json")
        .filter(|_| path.is_file())
}

/// The locale a file or folder is named after. The name must be only a locale: `en.old.json` and `en.bak/` are
/// backups, not the English files.
pub(crate) fn locale_named(name: &str) -> Option<Locale> {
    if name.contains(['.', '@']) {
        return None;
    }

    Locale::parse(name).ok()
}

pub(crate) fn read_object(path: &Path) -> Result<Map<String, Value>> {
    let bytes = fs::read(path).map_err(|source| LocalizationError::Io {
        path: path.to_owned(),
        source,
    })?;

    serde_json::from_slice(&bytes).map_err(|error| LocalizationError::InvalidFile {
        path: path.to_owned(),
        message: format!("not a JSON object: {error}"),
    })
}
