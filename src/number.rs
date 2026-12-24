//! Numbers as a language writes them.

use std::fmt::Display;

use fixed_decimal::Decimal;
use icu_decimal::DecimalFormatter;
use icu_decimal::options::DecimalFormatterOptions;

use crate::locale::{Locale, locale};

/// Writes a number as the current language does, from CLDR as the browser's `Intl.NumberFormat`: `1,234.5` in English
/// and `1.234,5` in German.
///
/// Pass it as the `count` of a text that depends on a number, which Laravel fills in as Rust writes it otherwise:
///
/// ```no_run
/// use laravel::lang;
/// use laravel_rust_localization::number;
///
/// let notes = 1204;
///
/// // "1.204 Notizen" in German
/// let title = lang::choice!(notes, ":count note", ":count notes", count = number(notes));
/// ```
///
/// Text that isn't a decimal number, such as an infinite float, stays as it is.
#[must_use]
pub fn number(number: impl Display) -> String {
    written(&number.to_string(), &locale())
}

fn written(number: &str, locale: &Locale) -> String {
    let formatter = DecimalFormatter::try_new(locale.as_icu().into(), DecimalFormatterOptions::default());

    match (formatter, Decimal::try_from_str(number)) {
        (Ok(formatter), Ok(decimal)) => formatter.format(&decimal).to_string(),
        _ => number.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_decimal_number_stays_as_it_is() {
        assert_eq!(written("inf", &Locale::english()), "inf");
    }
}
