# laravel-rust-localization-macros

The `key!` macro of [`laravel-rust-localization`](https://crates.io/crates/laravel-rust-localization). Use it
through that crate's `macros` feature, not on its own:

```toml
laravel-rust-localization = { version = "0.1", features = ["macros"] }
```

`key!("app.profile.saved")` is the text `"app.profile.saved"`, after the build has checked that every language
under `lang/` translates it. A misspelled key, or a text only one language has, stops the build.

This is a community package. It is not made, maintained or endorsed by Laravel. MIT licensed.
