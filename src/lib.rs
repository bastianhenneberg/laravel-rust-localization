//! The language of each visitor for Laravel for Rust applications: found, kept, and shared with the pages.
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
//! Laravel for Rust translates texts itself, with `lang::get!` and a `lang/<locale>.json` for each language. This
//! package decides which of those languages a request gets: the one a visitor chose, or the one their browser asks for,
//! otherwise the default, `APP_LOCALE`.
//!
//! The sections below set the package up step by step and then say what it does, in detail.
//!
#![doc = include_str!("../docs/guide.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod config;
mod detect;
mod error;
mod files;
mod groups;
#[cfg(feature = "inertia")]
pub mod inertia;
mod locale;
mod negotiate;
mod number;
mod preference;
mod provider;
#[cfg(feature = "minijinja")]
mod view;

pub use config::{LocalizationConfig, Source};
pub use detect::{DetectLocale, Detected, Detector, forget_locale, remember_locale};
pub use error::{LocalizationError, Result};
pub use locale::{Locale, locale};
pub use negotiate::negotiate;
pub use number::number;
pub use preference::{PrefersLocale, in_locale_of, switch_to_locale_of};
pub use provider::{LocalizationExt, LocalizationServiceProvider};

#[doc = include_str!("../docs/readme-examples.md")]
#[cfg(doctest)]
struct ReadmeExamples;
