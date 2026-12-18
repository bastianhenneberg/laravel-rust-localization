//! Translations, locale detection and translated validation messages for Laravel for Rust applications.
//!
//! This is a community package. It is not made, maintained or endorsed by Laravel.
//!
//! Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
//! [CHANGELOG] with the steps to upgrade. Security fixes go to the latest minor version: report a vulnerability
//! privately as described in [SECURITY.md].
//!
//! [CHANGELOG]: https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/CHANGELOG.md
//! [SECURITY.md]: https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/SECURITY.md
//!
//! Each folder under `lang/` with translation files is a language your application offers. Visitors get the one their
//! browser asks for, otherwise the default: English, or the language you set in `APP_LOCALE`.
//!
//! The sections below set the package up step by step and then say what it does, in detail.
//!
#![doc = include_str!("../docs/guide.md")]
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
#[cfg(doctest)]
struct ReadmeExamples;
