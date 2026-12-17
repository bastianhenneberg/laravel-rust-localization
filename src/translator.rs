use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use icu_decimal::DecimalFormatter;
use icu_plurals::PluralRules;
use serde_json::{Map, Value};

use crate::catalog::Catalog;
use crate::error::Result;
use crate::locale::Locale;
use crate::params::{Params, substitute};
use crate::plural::{self, Count, Message};

type MissingHandler = Arc<dyn Fn(&Locale, &str) -> Option<String> + Send + Sync>;

/// The most steps a chain of custom fallbacks is followed, so a mistake such as `a -> b -> a` ends.
const MAX_FALLBACK_STEPS: usize = 8;

/// The most entries each cache holds. A request can only name locales the application supports, but
/// a caller of [`Translator`] can pass any, and a cache must not grow without bound. When it is
/// full it is emptied, which only costs rebuilding what is used next.
const MAX_CACHED_ENTRIES: usize = 256;

/// A small cache, for what is built from the catalog on first use and never changes after.
struct Cache<K, V>(Mutex<HashMap<K, V>>);

impl<K: Eq + Hash, V: Clone> Cache<K, V> {
    fn new() -> Self {
        Self(Mutex::new(HashMap::new()))
    }

    /// The value for a key, building and keeping it when it isn't there.
    fn get_or_insert_with(&self, key: K, build: impl FnOnce() -> V) -> V {
        let mut cache = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(value) = cache.get(&key) {
            return value.clone();
        }

        let value = build();
        if cache.len() >= MAX_CACHED_ENTRIES {
            cache.clear();
        }
        cache.insert(key, value.clone());

        value
    }
}

/// Looks up translations.
///
/// A `Translator` is cheap to clone: clones share one catalog and one set of caches. Build one
/// with [`Translator::builder`]. Inside a request, the [middleware](crate::DetectLocale) sets the
/// locale for you and [`trans`](crate::trans) uses it; this type is the explicit form, which takes
/// the locale as an argument and works anywhere, such as in a job or a console command.
///
/// ```
/// use laravel_rust_localization::{Catalog, Locale, Translator};
///
/// let mut catalog = Catalog::new();
/// catalog.add_json(&Locale::parse("en")?, None, r#"{"hello": "Hello, :name!"}"#)?;
/// catalog.add_json(&Locale::parse("fr")?, None, r#"{"hello": "Bonjour, :name !"}"#)?;
///
/// let translator = Translator::builder().catalog(catalog).build();
/// let fr = Locale::parse("fr-CA")?;
///
/// // fr-CA falls back to fr.
/// assert_eq!(translator.translate(&fr, "hello", [("name", "Ada")]), "Bonjour, Ada !");
/// // A missing key is returned as it is.
/// assert_eq!(translator.translate(&fr, "missing.key", ()), "missing.key");
/// # Ok::<_, laravel_rust_localization::LocalizationError>(())
/// ```
///
/// # The fallback chain
///
/// For a locale such as `fr-CA`, a key is looked up in `fr-CA`, then `fr`, then any
/// [custom fallback](TranslatorBuilder::fallback), then the [fallback locale](TranslatorBuilder::fallback_locale)
/// (`en` unless you change it) and its parents. The first locale that has the key wins.
#[derive(Clone)]
pub struct Translator(Arc<Inner>);

struct Inner {
    catalog: Catalog,
    default_locale: Locale,
    fallback_locale: Locale,
    fallbacks: HashMap<Locale, Locale>,
    on_missing: Option<MissingHandler>,
    /// The chains of the locales with translations, worked out when the translator is built.
    chains: HashMap<Locale, Arc<[Locale]>>,
    /// The chains of any other locale a caller asks for.
    other_chains: Cache<Locale, Arc<[Locale]>>,
    /// What [`Translator::export`] built, by locale and groups: every Inertia page asks for the same.
    exports: Cache<(Locale, Vec<String>), Arc<Exported>>,
    /// The plural rules of each locale with translations: a plural message is always chosen by the
    /// rules of the locale it was found in.
    plural_rules: HashMap<Locale, PluralRules>,
    /// How each locale with translations writes numbers: `:count` in a plural message, as the
    /// locale it was found in writes it.
    formatters: HashMap<Locale, DecimalFormatter>,
}

impl Translator {
    /// Starts a translator.
    #[must_use]
    pub fn builder() -> TranslatorBuilder {
        TranslatorBuilder::default()
    }

    /// The locale used when a request doesn't name one. `en` unless you change it.
    #[must_use]
    pub fn default_locale(&self) -> &Locale {
        &self.0.default_locale
    }

    /// The locale tried last, when a key is missing in the requested one. `en` unless you change it.
    #[must_use]
    pub fn fallback_locale(&self) -> &Locale {
        &self.0.fallback_locale
    }

    /// Every locale that has at least one translation, sorted.
    #[must_use]
    pub fn locales(&self) -> Vec<Locale> {
        self.0.catalog.locales().into_iter().collect()
    }

    /// The locales a key is looked up in, most specific first, without repeats.
    ///
    /// ```
    /// use laravel_rust_localization::{Locale, Translator};
    ///
    /// let translator = Translator::builder().build();
    /// let chain: Vec<_> = translator.chain(&Locale::parse("fr-CA")?).iter().map(Locale::tag).collect();
    /// assert_eq!(chain, ["fr-CA", "fr", "en"]);
    /// # Ok::<_, laravel_rust_localization::LocalizationError>(())
    /// ```
    #[must_use]
    pub fn chain(&self, locale: &Locale) -> Vec<Locale> {
        self.chain_of(locale).to_vec()
    }

    fn chain_of(&self, locale: &Locale) -> Arc<[Locale]> {
        if let Some(chain) = self.0.chains.get(locale) {
            return Arc::clone(chain);
        }

        self.0.other_chains.get_or_insert_with(locale.clone(), || {
            build_chain(locale, &self.0.fallbacks, &self.0.fallback_locale).into()
        })
    }

    /// Whether the key has a translation in the locale or anywhere in its fallback chain.
    #[must_use]
    pub fn has(&self, locale: &Locale, key: &str) -> bool {
        self.find(locale, key, |_, _| ()).is_some()
    }

    /// The message for a key, and the locale of the fallback chain it was found in, as `pick` sees it.
    fn find<'a, T>(&'a self, locale: &Locale, key: &str, pick: impl Fn(&'a Message, &Locale) -> T) -> Option<T> {
        self.chain_of(locale)
            .iter()
            .find_map(|each| Some(pick(self.0.catalog.find(each, key)?, each)))
    }

    /// Translates a key, filling its `:name` placeholders.
    ///
    /// A key that has no translation anywhere in the fallback chain is returned as it is, or
    /// replaced by the [missing-key handler](TranslatorBuilder::on_missing). A plural message gives
    /// its `other` form; use [`choice`](Self::choice) to choose by a number.
    #[must_use]
    pub fn translate(&self, locale: &Locale, key: &str, params: impl Into<Params>) -> String {
        match self.find(locale, key, |message, _| message) {
            Some(message) => substitute(message.text(), &params.into()),
            None => self.missing(locale, key),
        }
    }

    /// Translates a plural message, choosing the text by a number, as Laravel's `trans_choice`.
    ///
    /// The number picks one of the message's [plural forms](Catalog#plural-messages) by the rules of
    /// the language the message was found in, and fills `:count` unless `params` sets it. An exact
    /// form such as `=0` wins over the plural forms. A plain text is the same for every number.
    ///
    /// ```
    /// use laravel_rust_localization::{Catalog, Locale, Translator};
    ///
    /// let mut catalog = Catalog::new();
    /// let english = r#"{"roles": {"=0": "No roles", "one": ":count role", "other": ":count roles"}}"#;
    /// let polish = r#"{"roles": {"one": ":count rola", "few": ":count role", "many": ":count ról",
    ///     "other": ":count roli"}}"#;
    /// catalog.add_json(&Locale::parse("en")?, None, english)?;
    /// catalog.add_json(&Locale::parse("pl")?, None, polish)?;
    /// let translator = Translator::builder().catalog(catalog).build();
    /// let (en, pl) = (Locale::parse("en")?, Locale::parse("pl")?);
    ///
    /// assert_eq!(translator.choice(&en, "roles", 0, ()), "No roles");
    /// assert_eq!(translator.choice(&en, "roles", 1, ()), "1 role");
    /// assert_eq!(translator.choice(&pl, "roles", 3, ()), "3 role");
    /// assert_eq!(translator.choice(&pl, "roles", 5, ()), "5 ról");
    /// # Ok::<_, laravel_rust_localization::LocalizationError>(())
    /// ```
    #[must_use]
    pub fn choice(&self, locale: &Locale, key: &str, count: impl Into<Count>, params: impl Into<Params>) -> String {
        let found = self.find(locale, key, |message, found_in| {
            (
                message,
                self.0.plural_rules.get(found_in),
                self.0.formatters.get(found_in),
            )
        });
        let Some((message, rules, formatter)) = found else {
            return self.missing(locale, key);
        };
        let count = count.into();
        let mut params = params.into();
        params.insert("count", count.written(formatter));

        substitute(message.for_count(&count, rules), &params)
    }

    /// The text of the first of `keys` that is translated, looking through the locale's fallback
    /// chain, and the locale it was found in.
    pub(crate) fn find_text(&self, locale: &Locale, keys: &[String]) -> Option<(Locale, &str)> {
        self.chain_of(locale)
            .iter()
            .find_map(|each| Some((each.clone(), self.0.catalog.find_first(each, keys)?)))
    }

    fn missing(&self, locale: &Locale, key: &str) -> String {
        self.0
            .on_missing
            .as_ref()
            .and_then(|handler| handler(locale, key))
            .unwrap_or_else(|| key.to_owned())
    }

    /// Every translation for a locale, with fallbacks applied, as a nested JSON object: dotted keys
    /// become nested groups.
    ///
    /// Give `groups` to limit the result to keys under those prefixes, such as `["messages"]`;
    /// an empty list means everything. This is what a single-page app needs to translate on the
    /// client, such as through Inertia.
    ///
    /// ```
    /// use laravel_rust_localization::{Catalog, Locale, Translator};
    /// use serde_json::json;
    ///
    /// let mut catalog = Catalog::new();
    /// catalog.add_json(&Locale::parse("en")?, Some("messages"), r#"{"hi": "Hello", "nav": {"home": "Home"}}"#)?;
    /// let translator = Translator::builder().catalog(catalog).build();
    ///
    /// let all = translator.export(&Locale::parse("en")?, &[]);
    /// assert_eq!(all, json!({"messages": {"hi": "Hello", "nav": {"home": "Home"}}}));
    /// # Ok::<_, laravel_rust_localization::LocalizationError>(())
    /// ```
    #[must_use]
    pub fn export(&self, locale: &Locale, groups: &[&str]) -> Value {
        self.exported(locale, groups).texts.clone()
    }

    /// [`export`](Self::export), built once for each locale and set of groups.
    pub(crate) fn exported(&self, locale: &Locale, groups: &[&str]) -> Arc<Exported> {
        let key = (locale.clone(), groups.iter().map(|group| (*group).to_owned()).collect());

        self.0
            .exports
            .get_or_insert_with(key, || Arc::new(Exported::new(self.build_export(locale, groups))))
    }

    fn build_export(&self, locale: &Locale, groups: &[&str]) -> Value {
        let in_groups = |key: &str| {
            groups.is_empty()
                || groups.iter().any(|group| {
                    key.strip_prefix(group)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
                })
        };

        // Least specific first, so a more specific locale overwrites it; in key order, so the same
        // files always give the same result.
        let chain = self.chain_of(locale);
        let mut texts: BTreeMap<&str, (&Message, &Locale)> = BTreeMap::new();
        for each in chain.iter().rev() {
            texts.extend(
                self.0
                    .catalog
                    .entries(each)
                    .into_iter()
                    .filter(|(key, _)| in_groups(key))
                    .map(|(key, message)| (key, (message, each))),
            );
        }

        let mut root = Map::new();
        for (key, (message, found_in)) in texts {
            // A plural message from a fallback is chosen by its own language's rules, in the browser too.
            let written_in = (found_in != locale).then_some(found_in);
            insert_nested(&mut root, key, message.to_json(written_in));
        }

        Value::Object(root)
    }
}

/// The locales a key is looked up in for `locale`: the locale and its parents, then its custom
/// fallbacks and theirs, then the fallback locale and its parents, without repeats.
fn build_chain(locale: &Locale, fallbacks: &HashMap<Locale, Locale>, fallback_locale: &Locale) -> Vec<Locale> {
    let mut chain: Vec<Locale> = Vec::new();
    let mut push_all = |locales: Vec<Locale>| {
        for locale in locales {
            if !chain.contains(&locale) {
                chain.push(locale);
            }
        }
    };
    let fallback_of = |locale: &Locale| {
        locale
            .chain()
            .into_iter()
            .find_map(|each| fallbacks.get(&each).cloned())
    };

    push_all(locale.chain());

    let mut current = fallback_of(locale);
    for _ in 0..MAX_FALLBACK_STEPS {
        let Some(next) = current else { break };
        push_all(next.chain());
        current = fallback_of(&next);
    }

    push_all(fallback_locale.chain());

    chain
}

/// Puts `value` at a dotted path of nested objects. A path that runs into a message is skipped.
fn insert_nested(root: &mut Map<String, Value>, key: &str, value: Value) {
    let mut segments: Vec<&str> = key.split('.').collect();
    let Some(last) = segments.pop() else { return };

    let mut node = root;
    for segment in segments {
        let entry = node
            .entry(segment.to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        match entry {
            Value::Object(map) => node = map,
            _ => return,
        }
    }
    node.insert(last.to_owned(), value);
}

impl std::fmt::Debug for Translator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Translator")
            .field("default_locale", &self.0.default_locale)
            .field("fallback_locale", &self.0.fallback_locale)
            .field("locales", &self.locales())
            .finish_non_exhaustive()
    }
}

/// Builds a [`Translator`].
#[derive(Default)]
pub struct TranslatorBuilder {
    catalog: Catalog,
    default_locale: Option<Locale>,
    fallback_locale: Option<Locale>,
    fallbacks: HashMap<Locale, Locale>,
    on_missing: Option<MissingHandler>,
}

impl std::fmt::Debug for TranslatorBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TranslatorBuilder")
            .field("default_locale", &self.default_locale)
            .field("fallback_locale", &self.fallback_locale)
            .field("fallbacks", &self.fallbacks)
            .field("on_missing", &self.on_missing.is_some())
            .finish_non_exhaustive()
    }
}

impl TranslatorBuilder {
    /// Uses this catalog, replacing any added so far.
    #[must_use]
    pub fn catalog(mut self, catalog: Catalog) -> Self {
        self.catalog = catalog;
        self
    }

    /// Adds the translations that ship with this package: the framework's validation messages in
    /// English and German. They go under whatever you add afterwards.
    ///
    /// # Errors
    ///
    /// Never in practice: this crate's tests load the bundled files.
    pub fn bundled(mut self) -> Result<Self> {
        let mut catalog = Catalog::bundled()?;
        let existing = std::mem::take(&mut self.catalog);
        catalog.append(existing);
        self.catalog = catalog;
        Ok(self)
    }

    /// Adds a `lang` directory on top of what is already there.
    ///
    /// # Errors
    ///
    /// When the directory or a file in it can't be read or isn't valid. See
    /// [`Catalog::add_directory`].
    pub fn directory(mut self, path: impl AsRef<Path>) -> Result<Self> {
        self.catalog.add_directory(path)?;
        Ok(self)
    }

    /// The locale used when a request doesn't name one. Defaults to `en`.
    #[must_use]
    pub fn default_locale(mut self, locale: Locale) -> Self {
        self.default_locale = Some(locale);
        self
    }

    /// The locale tried last when a key is missing. Defaults to `en`.
    #[must_use]
    pub fn fallback_locale(mut self, locale: Locale) -> Self {
        self.fallback_locale = Some(locale);
        self
    }

    /// When a key is missing in `from` (and its parents), try `to` next. For example, Brazilian
    /// Portuguese can fall back to European Portuguese before English.
    #[must_use]
    pub fn fallback(mut self, from: Locale, to: Locale) -> Self {
        self.fallbacks.insert(from, to);
        self
    }

    /// Decides what a missing key becomes. Return `None` to leave the key as it is. Use it to log
    /// untranslated keys, or to mark them while you develop.
    #[must_use]
    pub fn on_missing(mut self, handler: impl Fn(&Locale, &str) -> Option<String> + Send + Sync + 'static) -> Self {
        self.on_missing = Some(Arc::new(handler));
        self
    }

    /// Builds the translator.
    #[must_use]
    pub fn build(self) -> Translator {
        let default_locale = self.default_locale.unwrap_or_else(Locale::english);
        let fallback_locale = self.fallback_locale.unwrap_or_else(Locale::english);

        let chains = self
            .catalog
            .locales()
            .into_iter()
            .chain([default_locale.clone(), fallback_locale.clone()])
            .map(|locale| {
                let chain = build_chain(&locale, &self.fallbacks, &fallback_locale).into();
                (locale, chain)
            })
            .collect();

        let plural_rules = self
            .catalog
            .locales()
            .into_iter()
            .filter_map(|locale| Some((locale.clone(), plural::rules(&locale)?)))
            .collect();
        let formatters = self
            .catalog
            .locales()
            .into_iter()
            .filter_map(|locale| Some((locale.clone(), plural::formatter(&locale)?)))
            .collect();

        Translator(Arc::new(Inner {
            catalog: self.catalog,
            plural_rules,
            formatters,
            default_locale,
            fallback_locale,
            fallbacks: self.fallbacks,
            on_missing: self.on_missing,
            chains,
            other_chains: Cache::new(),
            exports: Cache::new(),
        }))
    }
}

/// The translations of a locale and groups, as [`Translator::export`] gives them, and a version that
/// changes when they do.
#[derive(Debug)]
pub(crate) struct Exported {
    pub(crate) texts: Value,
    #[cfg(feature = "inertia")]
    pub(crate) version: String,
}

impl Exported {
    fn new(texts: Value) -> Self {
        Self {
            #[cfg(feature = "inertia")]
            version: format!("{:016x}", fnv1a(texts.to_string().as_bytes())),
            texts,
        }
    }
}

/// FNV-1a, 64 bits: the same texts give the same number in every build and on every server, and it
/// only tells versions apart, so it needs no cryptographic hash.
#[cfg(feature = "inertia")]
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_translator_can_be_shared_between_threads() {
        fn assert_send_sync<T: Send + Sync + 'static>() {}
        assert_send_sync::<Translator>();
        assert_send_sync::<crate::ValidationTranslator>();
        assert_send_sync::<crate::DetectLocale>();
        assert_send_sync::<crate::Detector>();
        assert_send_sync::<crate::Scope>();
    }

    #[test]
    fn an_export_is_built_once_for_each_locale_and_set_of_groups() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(&Locale::english(), Some("messages"), r#"{"hi": "Hello"}"#)
            .unwrap();
        let translator = Translator::builder().catalog(catalog).build();
        let english = Locale::english();

        let first = translator.exported(&english, &["messages"]);
        assert!(Arc::ptr_eq(&first, &translator.exported(&english, &["messages"])));
        assert!(!Arc::ptr_eq(&first, &translator.exported(&english, &[])));
        assert_eq!(first.texts, translator.export(&english, &["messages"]));
    }

    #[cfg(feature = "inertia")]
    #[test]
    fn an_export_has_a_version_that_changes_with_its_texts() {
        let translator_saying = |hello: &str| {
            let mut catalog = Catalog::new();
            catalog
                .add_json(&Locale::english(), Some("messages"), &format!(r#"{{"hi": "{hello}"}}"#))
                .unwrap();
            Translator::builder().catalog(catalog).build()
        };
        let english = Locale::english();
        let version = |translator: &Translator| translator.exported(&english, &["messages"]).version.clone();

        assert_eq!(
            version(&translator_saying("Hello")),
            version(&translator_saying("Hello"))
        );
        assert_ne!(
            version(&translator_saying("Hello")),
            version(&translator_saying("Hello!"))
        );
        assert_eq!(version(&translator_saying("Hello")).len(), 16);
    }

    #[cfg(feature = "inertia")]
    #[test]
    fn the_version_is_fnv_1a() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn the_chains_of_translated_locales_are_ready_without_the_cache() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(&Locale::parse("de").unwrap(), None, r#"{"hi": "Hallo"}"#)
            .unwrap();
        let translator = Translator::builder().catalog(catalog).build();

        assert_eq!(translator.translate(&Locale::parse("de").unwrap(), "hi", ()), "Hallo");
        assert!(translator.0.other_chains.0.lock().unwrap().is_empty());

        let _ = translator.chain(&Locale::parse("fr").unwrap());
        assert_eq!(translator.0.other_chains.0.lock().unwrap().len(), 1);
    }

    #[test]
    fn the_cache_stays_bounded() {
        let translator = Translator::builder().build();

        // More locales than the cache holds, each used once, then the first again.
        let languages: Vec<Locale> = (0..MAX_CACHED_ENTRIES + 40)
            .map(|index| {
                let first = char::from(b'a' + u8::try_from(index / 26 % 26).unwrap());
                let second = char::from(b'a' + u8::try_from(index % 26).unwrap());
                Locale::parse(&format!("{first}{second}")).unwrap()
            })
            .collect();
        for locale in &languages {
            let _ = translator.chain(locale);
        }

        assert!(translator.0.other_chains.0.lock().unwrap().len() <= MAX_CACHED_ENTRIES);
        // And it still answers correctly after being emptied.
        assert_eq!(
            translator.chain(&languages[0]),
            [languages[0].clone(), Locale::english()]
        );
    }
}
