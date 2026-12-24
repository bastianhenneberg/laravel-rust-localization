# Laravel Rust Localization

Die Sprache jedes Besuchers für Anwendungen mit [Laravel for Rust](https://github.com/laravel/rust-framework): Laravel
übersetzt, dieses Paket entscheidet, in welche Sprache.

Das ist ein Community-Paket. Laravel stellt es nicht her, pflegt es nicht und befürwortet es nicht.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-localization.svg)](https://crates.io/crates/laravel-rust-localization)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-localization)](https://docs.rs/laravel-rust-localization)
[![CI](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-localization/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-localization.svg)](LICENSE)

[English](README.md)

- **Spracherkennung.** Aus `?lang=`, einem Cookie, das die Wahl des Besuchers gesetzt hat, oder `Accept-Language`, mit
  Blick auf die Schrift: Ein taiwanischer Browser bekommt traditionelles Chinesisch, kein vereinfachtes.
- **Eine Wahl, die bleibt**: für einen Browser mit `remember_locale`, oder im Profil mit `switch_to_locale_of`.
- **Nur Sprachen, die du anbietest.** Jede `lang/<locale>.json` ist eine; die Standardsprache, `APP_LOCALE`, bleibt
  immer.
- **Laravels eigene Meldungen auf Deutsch**: Validierungsfehler, eine gescheiterte Anmeldung, die Mails zum Zurücksetzen
  des Passworts und zum Bestätigen der Adresse.
- **Inertia und Views.** Deine Übersetzungen, die Sprache und die Schreibrichtung für Inertia-Seiten, `locale()` und
  `dir()` für MiniJinja-Templates, und Zahlen so, wie jede Sprache sie schreibt. Inertia-Seiten bekommen jeden Text aus
  `lang/`: Was ein Besucher nicht lesen darf, gehört nicht hinein.
- **Begrenzt bei fremder Eingabe.** Sprach-Tags und `Accept-Language`-Header haben Obergrenzen.

Keine Datenbank.

## Schnellstart

Laravel for Rust 0.5 · Rust 1.99. Du brauchst keine Datenbank.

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

Eine deutsche Textdatei, `lang/de.json`, mit dem englischen Text als Schlüssel:

```json
{ "Welcome": "Willkommen", "Hello, :name!": "Hallo, :name!" }
```

```rust
use laravel::lang;

let title = lang::get!("Welcome");
let greeting = lang::get!("Hello, :name!", name = user.name);
```

Ein Besucher, dessen Browser Deutsch wünscht, liest jetzt „Willkommen“. Die
[Anleitung auf docs.rs](https://docs.rs/laravel-rust-localization) (auf Englisch) behandelt Erkennung, eine Sprache im
Profil, Inertia, Views und die Konfiguration;
[Laravels Dokumentation](https://github.com/laravel/rust-framework/blob/0.x/docs/localization.md) behandelt
Übersetzungsdateien, Platzhalter und Pluralformen.

Deine Texte liegen noch in Gruppen, `lang/<locale>/<group>.json`, wie vor 0.9? Sie gehen bis 1.0 weiter:
[UPGRADE.de.md](UPGRADE.de.md) sagt, wie du sie umziehst.

Dieses Paket begann als Kopie von [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization)
0.1.0 von Moiz Haider, unter der MIT-Lizenz, deren Hinweis in [LICENSE](LICENSE) erhalten ist. Es läuft auf
`laravel-rust` 0.5, lässt übersetzte Routen weg und überlässt das Übersetzen seit 0.9 Laravel selbst.

## Stand

Früh und in Bewegung mit Laravel for Rust (0.x). Eine Minor-Version kann bestehenden Code brechen; jeder Bruch steht im
[CHANGELOG](CHANGELOG.md), mit den Schritten zum Umstieg. Sicherheitskorrekturen gibt es für die neueste Minor-Version:
Sicherheitslücken bitte vertraulich melden, wie in [SECURITY.md](SECURITY.md) beschrieben.

## Lizenz

MIT, siehe [LICENSE](LICENSE).
