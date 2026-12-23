# Laravel Rust Localization

Übersetzungen, Spracherkennung und übersetzte Validierungsmeldungen für Anwendungen mit
[Laravel for Rust](https://github.com/laravel/rust-framework).

Das ist ein Community-Paket. Laravel stellt es nicht her, pflegt es nicht und befürwortet es nicht.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-localization.svg)](https://crates.io/crates/laravel-rust-localization)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-localization)](https://docs.rs/laravel-rust-localization)
[![CI](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-localization.svg)](LICENSE)

[English](README.md)

- **Eine Sprache je Ordner.** Jeder Ordner unter `lang/` mit Übersetzungsdateien ist eine Sprache, die deine
  Anwendung anbietet; die Standardsprache, Englisch oder `APP_LOCALE`, bleibt immer.
- **Spracherkennung.** Aus `?lang=`, einem Cookie, das die Wahl des Besuchers gesetzt hat, oder `Accept-Language`, mit
  Blick auf die Schrift: Ein taiwanischer Browser bekommt traditionelles Chinesisch, kein vereinfachtes.
- **Eine Rückfallkette.** `de-AT` fällt auf `de` zurück, dann auf die Rückfallsprache. Ein fehlender Schlüssel liefert
  den Schlüssel selbst; ein selbst gebauter `Translator` kann stattdessen eine Funktion bekommen.
- **Pluralformen** nach den CLDR-Regeln jeder Sprache, mit `:count` so geschrieben, wie die Sprache Zahlen schreibt.
- **Übersetzte Validierungsmeldungen.** Die Validierungsfehler des Frameworks erscheinen in der Sprache des
  Besuchers. Englisch und Deutsch sind dabei.
- **Views und Inertia.** `t()`, `locale()` und `dir()` in MiniJinja-Templates, und Übersetzungen für Inertia-Seiten.
- **Begrenzt bei fremder Eingabe.** Sprach-Tags, `Accept-Language`-Header und Übersetzungsdateien haben Obergrenzen.

Keine Datenbank.

## Schnellstart

Laravel for Rust 0.5 · Rust 1.99. Du brauchst keine Datenbank: Übersetzungen liegen in Dateien.

```sh
cargo add laravel-rust-localization
```

```rust
use laravel::Application;
use laravel_rust_localization::LocalizationExt;

Application::configure()
    .with_localization()
    // ...
```

Eine deutsche Textdatei, `lang/de/messages.json`:

```json
{ "welcome": "Willkommen", "greeting": "Hallo, :name!" }
```

```rust
use laravel_rust_localization::{trans, trans_with};

let title = trans("messages.welcome");
let greeting = trans_with("messages.greeting", [("name", user.name.as_str())]);
```

In einer Anfrage nutzt `trans` die Sprache des Besuchers. Die
[Anleitung auf docs.rs](https://docs.rs/laravel-rust-localization) (auf Englisch) behandelt Übersetzungsdateien,
Pluralformen, Erkennung, Validierungsmeldungen, Views, Inertia und die Konfiguration.

## Die Übersetzungen von Laravel for Rust

Laravel for Rust 0.5 bringt [eigene Übersetzungen](https://github.com/laravel/rust-framework/blob/0.x/docs/localization.md)
mit: eine `lang/<locale>.json` je Sprache mit dem englischen Text als Schlüssel, `lang::get!` und `lang::choice!` mit
Pluralformen, eine Sprache je Anfrage über `lang::set_locale` und die eigenen Meldungen übersetzt. Es liest
`lang/<locale>.json` beim Start der Anwendung selbst, deshalb erlaubt dieses Paket dort nur Texte und Pluralformen;
Gruppen gehören nach `lang/<locale>/<group>.json`, das das Framework nicht anfasst. Die Sprache, die dieses Paket
erkennt, ist seine eigene: Es ruft `lang::set_locale` nicht auf, `lang::get!` bleibt also bei `APP_LOCALE`, solange die
Anwendung sie nicht setzt.

Dieses Paket begann als Kopie von [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization)
0.1.0 von Moiz Haider, unter der MIT-Lizenz, deren Hinweis in [LICENSE](LICENSE) erhalten ist. Es läuft auf
`laravel-rust` 0.5, lässt übersetzte Routen weg und bringt Validierungsmeldungen nur auf Englisch und Deutsch mit.

## Stand

Früh und in Bewegung mit Laravel for Rust (0.x). Eine Minor-Version kann bestehenden Code brechen; jeder Bruch steht im
[CHANGELOG](CHANGELOG.md), mit den Schritten zum Umstieg. Sicherheitskorrekturen gibt es für die neueste Minor-Version:
Sicherheitslücken bitte vertraulich melden, wie in [SECURITY.md](SECURITY.md) beschrieben.

## Lizenz

MIT, siehe [LICENSE](LICENSE).
