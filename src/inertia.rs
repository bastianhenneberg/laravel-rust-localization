//! Sharing the locale and translations with Inertia pages.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia::{IntoProp, Prop, Props};
use serde_json::{Map, Value};

use crate::detect::Detector;
use crate::files::Translations;
use crate::locale::{Locale, locale};

/// Props to share with every Inertia page: the locale, the fallback locale, the text direction, the
/// supported locales, and the application's translations.
///
/// Call it from your `HandleInertiaRequests` middleware:
///
/// ```
/// # use laravel::http::Request;
/// use laravel::inertia::{self, Props};
///
/// # struct HandleInertiaRequests;
/// impl inertia::Middleware for HandleInertiaRequests {
///     async fn share(&self, _request: &Request) -> laravel::Result<Props> {
///         laravel_rust_localization::inertia::shared().await
///     }
/// }
/// ```
///
/// The props are `locale`, `fallbackLocale`, `dir`, `locales`, `localeSwitcher` (whether there is more
/// than one locale to choose), and `translations`: the texts of the application's `lang` directory by their English
/// text, on every visit, or once for each locale and version of the texts with
/// [`translations_once`](crate::LocalizationConfig::translations_once).
///
/// # Errors
///
/// When the application doesn't have the package's provider.
pub async fn shared() -> laravel::Result<Props> {
    let detector = laravel::resolve::<Detector>().await?;
    let pages = laravel::resolve::<PageTexts>().await?;
    let locale = locale();
    let locales: Vec<String> = detector.supported().iter().map(Locale::tag).collect();

    Ok(laravel::inertia::props! {
        locale => locale.tag(),
        fallbackLocale => pages.fallback.tag(),
        dir => locale.dir(),
        localeSwitcher => detector.offers_a_choice(),
        locales => locales,
        translations => pages.prop(&locale),
    })
}

/// The application's translations as its pages get them, ready for each locale it offers.
#[derive(Debug)]
pub(crate) struct PageTexts {
    translations: Translations,
    fallback: Locale,
    offered: BTreeMap<Locale, Arc<Exported>>,
    once: bool,
}

/// The texts of one locale, and a version that changes when they do.
#[derive(Debug)]
struct Exported {
    texts: Value,
    version: String,
}

impl PageTexts {
    pub(crate) fn new(translations: Translations, offered: &[Locale], fallback: Locale, once: bool) -> Self {
        let mut pages = Self {
            translations,
            fallback,
            offered: BTreeMap::new(),
            once,
        };
        pages.offered = offered
            .iter()
            .map(|locale| (locale.clone(), Arc::new(pages.export(locale))))
            .collect();

        pages
    }

    /// The translations of `locale`: once for each locale and version, under a key the client keeps them by, so a new
    /// language or changed texts come at once.
    fn prop(&self, locale: &Locale) -> Prop {
        let exported = self
            .offered
            .get(locale)
            .map_or_else(|| Arc::new(self.export(locale)), Arc::clone);
        if !self.once {
            return exported.texts.clone().into_prop();
        }
        let key = format!("translations.{}.{}", locale.tag(), exported.version);

        laravel::inertia::once(async move || exported.texts.clone()).once_as(key)
    }

    /// Every text there is for `locale`, found as the framework does: in the locale, then in the broader ones it
    /// belongs to, then the same for the fallback locale.
    fn export(&self, locale: &Locale) -> Exported {
        let mut texts = Map::new();
        // Least specific first, so a more specific locale overwrites it.
        for found_in in locale.chain().iter().chain(&self.fallback.chain()).rev() {
            for (text, translation) in self.translations.get(found_in).into_iter().flatten() {
                if is_translated(translation) {
                    texts.insert(text.clone(), written_in(translation, found_in, locale));
                }
            }
        }
        let texts = Value::Object(texts);

        Exported {
            version: format!("{:016x}", fnv1a(texts.to_string().as_bytes())),
            texts,
        }
    }
}

/// Whether there is a translation yet: `lang:publish` adds texts with an empty one to fill in.
fn is_translated(translation: &Value) -> bool {
    let text = translation.get("other").unwrap_or(translation);

    text.as_str().is_some_and(|text| !text.is_empty())
}

/// `translation` for a page in `locale`. A plural text from another language names it under `@locale`, so the browser
/// chooses its form by that language's rules, as the server does.
fn written_in(translation: &Value, found_in: &Locale, locale: &Locale) -> Value {
    let mut translation = translation.clone();
    if found_in != locale
        && let Value::Object(forms) = &mut translation
    {
        forms.insert("@locale".to_owned(), found_in.tag().into());
    }

    translation
}

/// FNV-1a, 64 bits: the same texts give the same number in every build and on every server, and it
/// only tells versions apart, so it needs no cryptographic hash.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn locale(tag: &str) -> Locale {
        Locale::parse(tag).unwrap()
    }

    fn pages(files: &[(&str, Value)]) -> PageTexts {
        let translations = files
            .iter()
            .map(|(tag, texts)| (locale(tag), texts.as_object().unwrap().clone()))
            .collect();

        PageTexts::new(translations, &[], Locale::english(), true)
    }

    #[test]
    fn a_region_gets_its_own_texts_then_its_languages_then_the_fallbacks() {
        let pages = pages(&[
            ("de", json!({ "January": "Januar", "Save": "Speichern" })),
            ("de-AT", json!({ "January": "Jänner" })),
            (
                "en",
                json!({ "Save": "Save it", ":count notes": { "one": "a note", "other": ":count notes" } }),
            ),
        ]);

        assert_eq!(
            pages.export(&locale("de-AT")).texts,
            json!({
                "January": "Jänner",
                "Save": "Speichern",
                ":count notes": { "@locale": "en", "one": "a note", "other": ":count notes" },
            })
        );
    }

    #[test]
    fn a_text_without_a_translation_yet_stays_out() {
        let pages = pages(&[
            (
                "de",
                json!({ "Save": "", ":count notes": { "one": "", "other": "" }, "Home": "Start" }),
            ),
            ("en", json!({ "Save": "Save it" })),
        ]);

        assert_eq!(
            pages.export(&locale("de")).texts,
            json!({ "Save": "Save it", "Home": "Start" })
        );
    }

    #[test]
    fn the_version_follows_the_texts() {
        let version = |text: &str| pages(&[("de", json!({ "Save": text }))]).export(&locale("de")).version;

        assert_eq!(version("Speichern"), version("Speichern"));
        assert_ne!(version("Speichern"), version("Sichern"));
    }
}
