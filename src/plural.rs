use std::fmt;

use fixed_decimal::Decimal;
use icu_decimal::DecimalFormatter;
use icu_decimal::options::DecimalFormatterOptions;
use icu_plurals::{PluralCategory, PluralOperands, PluralRules};
use serde_json::{Map, Value};

use crate::locale::Locale;

/// The number a plural message is chosen by: any integer or floating-point number, or a number written out with
/// [`parse`](Count::parse).
///
/// It fills the message's `:count` placeholder as the language of the message writes numbers, such as `1,234.5` in
/// English and `1.234,5` in German. As text it is the number as Rust writes it.
///
/// ```
/// use laravel_rust_localization::Count;
///
/// assert_eq!(Count::from(3_usize).to_string(), "3");
/// assert_eq!(Count::from(1.5).to_string(), "1.5");
/// assert_eq!(Count::parse("1.50").map(|count| count.to_string()), Some("1.50".to_owned()));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Count {
    text: String,
    /// The number with the digits it shows; none for one that isn't a finite number, such as infinity.
    decimal: Option<Decimal>,
}

macro_rules! count_from_integer {
    ($($number:ty),*) => {$(
        impl From<$number> for Count {
            fn from(number: $number) -> Self {
                Self { text: number.to_string(), decimal: Some(Decimal::from(number)) }
            }
        }
    )*};
}

count_from_integer!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);

macro_rules! count_from_float {
    ($($number:ty),*) => {$(
        impl From<$number> for Count {
            fn from(number: $number) -> Self {
                let text = number.to_string();
                let decimal = Decimal::try_from_str(&text).ok();
                Self { text, decimal }
            }
        }
    )*};
}

count_from_float!(f32, f64);

impl Count {
    /// A number as written, with the digits it shows, such as `1.0` or `-2.50`. A float loses them: `1.0_f64` is
    /// `1`, and in languages such as English `1.0` takes another plural form than `1` ("1.0 roles", "1 role").
    /// `None` for text that isn't a decimal number.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let decimal = Decimal::try_from_str(text).ok()?;
        Some(Self {
            text: text.to_owned(),
            decimal: Some(decimal),
        })
    }

    /// The whole number it is, for a form such as `=0`.
    fn exact(&self) -> Option<i128> {
        self.text.parse().ok()
    }

    /// The plural form it takes in a language. A number the rules can't read takes `other`.
    fn category(&self, rules: &PluralRules) -> PluralCategory {
        self.decimal.as_ref().map_or(PluralCategory::Other, |decimal| {
            rules.category_for(PluralOperands::from(decimal))
        })
    }

    /// The number as a language writes it, with `formatter`; as Rust writes it without one, or where it isn't a
    /// finite number.
    pub(crate) fn written(&self, formatter: Option<&DecimalFormatter>) -> String {
        match (formatter, &self.decimal) {
            (Some(formatter), Some(decimal)) => formatter.format(decimal).to_string(),
            _ => self.text.clone(),
        }
    }
}

impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// A translation: a text, or a plural message with one text for each form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Message {
    Text(String),
    /// Boxed, so a text, by far the most common message, takes no more room than its `String`.
    Plural(Box<Plural>),
}

impl Message {
    /// The text without a number: a plural message's `other` form.
    pub(crate) fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Plural(plural) => &plural.other,
        }
    }

    /// The text for a number. A plain text is the same for every number, as in a language without
    /// plural forms.
    pub(crate) fn for_count(&self, count: &Count, rules: Option<&PluralRules>) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Plural(plural) => plural.choose(count, rules),
        }
    }

    /// The message as a translation file writes it. A plural message found in another locale than
    /// the one asked for names it under `@locale`, so the browser chooses by that language's rules.
    pub(crate) fn to_json(&self, written_in: Option<&Locale>) -> Value {
        match self {
            Self::Text(text) => Value::String(text.clone()),
            Self::Plural(plural) => {
                let mut json = plural.to_json();
                if let (Some(locale), Value::Object(object)) = (written_in, &mut json) {
                    object.insert("@locale".to_owned(), Value::String(locale.tag()));
                }
                json
            }
        }
    }
}

/// One text for each CLDR plural form of a language, plus texts for exact numbers, written as
/// `{"one": ":count role", "other": ":count roles", "=0": "no roles"}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Plural {
    other: String,
    forms: Vec<(PluralCategory, String)>,
    exact: Vec<(i128, String)>,
}

impl Plural {
    /// Reads a JSON object as a plural message when it looks like one: every value is a text, and
    /// every name is a plural form or an exact number with at least one form among them. Anything
    /// else is a group of texts.
    pub(crate) fn read(object: &Map<String, Value>, locale: &Locale) -> Option<Result<Self, String>> {
        let looks_plural = object.values().all(Value::is_string)
            && object
                .keys()
                .all(|name| name.starts_with('=') || category_named(name).is_some())
            && object.keys().any(|name| category_named(name).is_some());

        looks_plural.then(|| Self::parse(object, locale))
    }

    fn parse(object: &Map<String, Value>, locale: &Locale) -> Result<Self, String> {
        let needed = categories(locale);
        let language = || format!("{} uses {}", locale.tag(), forms_of(locale).join(", "));

        let mut other = None;
        let mut forms = Vec::new();
        let mut exact = Vec::new();
        for (name, text) in object {
            let text = text.as_str().unwrap_or_default().to_owned();
            if let Some(number) = name.strip_prefix('=') {
                let number: i128 = number
                    .parse()
                    .ok()
                    .filter(|number| format!("={number}") == *name)
                    .ok_or_else(|| {
                        format!("has `{name}`, which is not an exact whole number written as `=0` or `=12`")
                    })?;
                exact.push((number, text));
            } else if let Some(category) = category_named(name) {
                if !needed.contains(&category) {
                    return Err(format!(
                        "has the plural form `{name}`, which {} doesn't use ({})",
                        locale.tag(),
                        language()
                    ));
                }
                if category == PluralCategory::Other {
                    other = Some(text);
                } else {
                    forms.push((category, text));
                }
            }
        }

        let missing: Vec<&str> = needed
            .iter()
            .filter(|category| **category != PluralCategory::Other && !forms.iter().any(|(each, _)| each == *category))
            .chain(other.is_none().then_some(&PluralCategory::Other))
            .map(|category| category_name(*category))
            .collect();
        if !missing.is_empty() {
            let forms = missing
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!("lacks the plural form {forms} ({})", language()));
        }

        Ok(Self {
            other: other.unwrap_or_default(),
            forms,
            exact,
        })
    }

    fn choose(&self, count: &Count, rules: Option<&PluralRules>) -> &str {
        if let Some(number) = count.exact()
            && let Some((_, text)) = self.exact.iter().find(|(each, _)| *each == number)
        {
            return text;
        }
        let Some(rules) = rules else { return &self.other };
        let category = count.category(rules);

        self.forms
            .iter()
            .find(|(each, _)| *each == category)
            .map_or(&self.other, |(_, text)| text)
    }

    fn to_json(&self) -> Value {
        let mut object = Map::new();
        for (number, text) in &self.exact {
            object.insert(format!("={number}"), Value::String(text.clone()));
        }
        for (category, text) in &self.forms {
            object.insert(category_name(*category).to_owned(), Value::String(text.clone()));
        }
        object.insert("other".to_owned(), Value::String(self.other.clone()));

        Value::Object(object)
    }
}

/// The cardinal plural rules of a locale, as CLDR has them. A language CLDR doesn't know has only
/// `other`.
pub(crate) fn rules(locale: &Locale) -> Option<PluralRules> {
    PluralRules::try_new_cardinal(locale.as_icu().into()).ok()
}

/// How a locale writes numbers, as CLDR has it: its separators and grouping. A language CLDR doesn't know writes them
/// as Rust does.
pub(crate) fn formatter(locale: &Locale) -> Option<DecimalFormatter> {
    DecimalFormatter::try_new(locale.as_icu().into(), DecimalFormatterOptions::default()).ok()
}

/// The plural forms a locale uses, in CLDR's order, `other` last.
pub(crate) fn forms_of(locale: &Locale) -> Vec<&'static str> {
    categories(locale).into_iter().map(category_name).collect()
}

fn categories(locale: &Locale) -> Vec<PluralCategory> {
    rules(locale).map_or_else(|| vec![PluralCategory::Other], |rules| rules.categories().collect())
}

fn category_named(name: &str) -> Option<PluralCategory> {
    PluralCategory::get_for_cldr_string(name)
}

const fn category_name(category: PluralCategory) -> &'static str {
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn locale(tag: &str) -> Locale {
        Locale::parse(tag).unwrap()
    }

    fn plural(tag: &str, json: Value) -> Result<Plural, String> {
        let Value::Object(object) = json else {
            panic!("not an object")
        };
        Plural::read(&object, &locale(tag)).expect("looks like a plural")
    }

    fn choose(tag: &str, json: Value, count: impl Into<Count>) -> String {
        let rules = rules(&locale(tag));
        plural(tag, json)
            .unwrap()
            .choose(&count.into(), rules.as_ref())
            .to_owned()
    }

    #[test]
    fn german_and_english_have_one_and_other() {
        let roles = json!({"one": "1 Rolle", "other": "n Rollen"});

        assert_eq!(choose("de", roles.clone(), 1), "1 Rolle");
        assert_eq!(choose("de", roles.clone(), 0), "n Rollen");
        assert_eq!(choose("de", roles.clone(), 2), "n Rollen");
        assert_eq!(choose("de", roles, 1.5), "n Rollen");
    }

    #[test]
    fn polish_has_few_and_many() {
        let files = json!({"one": "plik", "few": "pliki", "many": "plików", "other": "pliku"});

        assert_eq!(choose("pl", files.clone(), 1), "plik");
        assert_eq!(choose("pl", files.clone(), 3), "pliki");
        assert_eq!(choose("pl", files.clone(), 22), "pliki");
        assert_eq!(choose("pl", files.clone(), 5), "plików");
        assert_eq!(choose("pl", files.clone(), 12), "plików");
        assert_eq!(choose("pl", files, 1.5), "pliku");
    }

    #[test]
    fn arabic_has_all_six() {
        let books = json!({"zero": "0", "one": "1", "two": "2", "few": "3-10", "many": "11-99", "other": "100"});

        for (count, form) in [
            (0, "0"),
            (1, "1"),
            (2, "2"),
            (3, "3-10"),
            (10, "3-10"),
            (11, "11-99"),
            (99, "11-99"),
            (100, "100"),
        ] {
            assert_eq!(choose("ar", books.clone(), count), form, "{count}");
        }
    }

    #[test]
    fn an_exact_number_beats_the_form() {
        let roles = json!({"=0": "keine Rollen", "one": "eine Rolle", "other": "n Rollen"});

        assert_eq!(choose("de", roles.clone(), 0), "keine Rollen");
        assert_eq!(choose("de", roles, 1), "eine Rolle");
    }

    #[test]
    fn a_negative_number_takes_the_form_of_its_size() {
        assert_eq!(choose("en", json!({"one": "one", "other": "other"}), -1), "one");
    }

    #[test]
    fn a_number_the_rules_cannot_read_takes_other() {
        assert_eq!(choose("en", json!({"one": "one", "other": "other"}), f64::NAN), "other");
        assert_eq!(
            choose("en", json!({"one": "one", "other": "other"}), f64::INFINITY),
            "other"
        );
    }

    #[test]
    fn a_missing_form_names_the_forms_the_language_uses() {
        assert_eq!(
            plural("pl", json!({"one": "plik", "other": "pliku"})).unwrap_err(),
            "lacks the plural form `few`, `many` (pl uses one, few, many, other)"
        );
        assert_eq!(
            plural("de", json!({"one": "Rolle"})).unwrap_err(),
            "lacks the plural form `other` (de uses one, other)"
        );
    }

    #[test]
    fn a_form_the_language_does_not_use_is_an_error() {
        assert_eq!(
            plural("de", json!({"one": "Rolle", "few": "Rollen", "other": "Rollen"})).unwrap_err(),
            "has the plural form `few`, which de doesn't use (de uses one, other)"
        );
    }

    #[test]
    fn an_exact_form_must_be_a_whole_number() {
        assert_eq!(
            plural("en", json!({"=one": "x", "one": "y", "other": "z"})).unwrap_err(),
            "has `=one`, which is not an exact whole number written as `=0` or `=12`"
        );
        for name in ["=01", "=+1", "=-0", "= 1"] {
            let error = plural("en", json!({name: "x", "one": "y", "other": "z"})).unwrap_err();
            assert!(error.starts_with(&format!("has `{name}`")), "{error}");
        }
    }

    #[test]
    fn a_group_of_texts_is_not_a_plural() {
        for group in [
            json!({"title": "Roles"}),
            json!({"one": {"nested": "x"}}),
            json!({"=0": "x"}),
            json!({}),
        ] {
            let Value::Object(object) = group else { unreachable!() };
            assert!(Plural::read(&object, &locale("en")).is_none(), "{object:?}");
        }
    }

    #[test]
    fn a_language_cldr_does_not_know_has_only_other() {
        assert_eq!(choose("tlh", json!({"other": "x"}), 1), "x");
    }

    #[test]
    fn a_regional_variant_uses_its_languages_rules() {
        assert_eq!(choose("de-AT", json!({"one": "1", "other": "n"}), 1), "1");
    }

    #[test]
    fn it_is_written_back_as_it_was_read() {
        let roles = json!({"=0": "keine", "one": "eine", "other": "viele"});

        assert_eq!(plural("de", roles.clone()).unwrap().to_json(), roles);
        assert_eq!(
            Message::Plural(Box::new(plural("de", roles).unwrap())).to_json(Some(&locale("de")))["@locale"],
            "de"
        );
    }
}
