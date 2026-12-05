# Laravel Rust Localization Macros

Das Makro `key!` von [`laravel-rust-localization`](https://crates.io/crates/laravel-rust-localization), mit ihm unter
derselben Version veröffentlicht. Füge dieses Crate nicht selbst hinzu: Schalte im Hauptcrate das Feature `macros`
ein, das es mitbringt und `key!` re-exportiert.

Dies ist ein Community-Paket. Es wird nicht von Laravel erstellt, gepflegt oder unterstützt. English: [README.md](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/macros/README.md).

```toml
laravel-rust-localization = { version = "0.2", features = ["macros"] }
```

```rust,ignore
use laravel_rust_localization::{key, trans};

let title = trans(key!("messages.welcome"));
```

`key!("messages.welcome")` ist der Text `"messages.welcome"`, nachdem der Bau geprüft hat, dass jede Sprache unter
`lang/` deines Crates ihn übersetzt. Ein vertippter Schlüssel oder ein Text, den nur eine Sprache hat, bricht den Bau
ab, und die Meldung nennt die Sprachen, denen er fehlt. Ein anderes Verzeichnis, relativ zu deinem Crate:
`key!("messages.welcome", lang = "resources/lang")`.

## Warum ein eigenes Crate

Ein prozedurales Makro liest Dateien, während dein Code kompiliert, und Rust führt eines nur aus einem Crate mit
`proc-macro = true` aus, das nichts als Makros exportieren darf. Deshalb liegt das Makro hier, und das Hauptcrate
re-exportiert es; `serde` und `serde_derive` sind genauso geteilt.

## Lizenz

MIT. Siehe `LICENSE`.
