# Laravel Rust Localization Macros

The `key!` macro of [`laravel-rust-localization`](https://crates.io/crates/laravel-rust-localization), released with
it under the same version. Don't add this crate yourself: turn on the main crate's `macros` feature, which brings it
along and re-exports `key!`.

This is a community package. It is not made, maintained or endorsed by Laravel. Deutsch: [README.de.md](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/macros/README.de.md).

```toml
laravel-rust-localization = { version = "0.1", features = ["macros"] }
```

```rust,ignore
use laravel_rust_localization::{key, trans};

let title = trans(key!("messages.welcome"));
```

`key!("messages.welcome")` is the text `"messages.welcome"`, after the build has checked that every language under
your crate's `lang/` translates it. A misspelled key, or a text only one language has, stops the build, and the
message names the languages that lack it. Another directory, relative to your crate:
`key!("messages.welcome", lang = "resources/lang")`.

## Why a crate of its own

A procedural macro reads files while your code compiles, and Rust only runs one from a crate marked
`proc-macro = true`, which can export nothing but macros. So the macro lives here, and the main crate re-exports it;
`serde` and `serde_derive` are split the same way.

## License

MIT. See `LICENSE`.
