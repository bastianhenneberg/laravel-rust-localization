#![cfg_attr(not(doctest), doc = include_str!("../README.md"))]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod catalog;
mod config;
mod detect;
mod error;
#[cfg(feature = "inertia")]
pub mod inertia;
mod locale;
mod negotiate;
mod params;
mod plural;
mod preference;
mod provider;
mod scope;
mod translator;
mod validation;
#[cfg(feature = "minijinja")]
mod view;

pub use catalog::Catalog;
pub use config::{LocalizationConfig, Source};
pub use detect::{DetectLocale, Detected, Detector, forget_locale, remember_locale};
pub use error::{LocalizationError, Result};
pub use locale::Locale;
pub use negotiate::negotiate;
pub use params::Params;
pub use plural::Count;
pub use preference::{PrefersLocale, in_locale_of};
pub use provider::{LocalizationExt, LocalizationServiceProvider};
pub use scope::{Scope, current_locale, locale, trans, trans_choice, trans_with};
pub use translator::{Translator, TranslatorBuilder};
pub use validation::ValidationTranslator;

#[doc = include_str!("../docs/readme-examples.md")]
#[cfg(all(doctest, feature = "inertia"))]
struct ReadmeExamples;
