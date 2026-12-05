#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(
    missing_docs,
    missing_debug_implementations,
    clippy::clone_on_ref_ptr,
    clippy::missing_errors_doc,
    clippy::must_use_candidate
)]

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
pub use detect::{DetectLocale, Detected, Detector};
pub use error::{LocalizationError, Result};
#[cfg(feature = "macros")]
pub use laravel_rust_localization_macros::key;
pub use locale::Locale;
pub use negotiate::negotiate;
pub use params::Params;
pub use plural::Count;
pub use preference::{PrefersLocale, in_locale_of};
pub use provider::{LocalizationExt, LocalizationServiceProvider};
pub use scope::{Scope, current_locale, locale, trans, trans_choice, trans_with};
pub use translator::{Translator, TranslatorBuilder};
pub use validation::ValidationTranslator;
