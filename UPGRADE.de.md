# Aktualisieren

English: [UPGRADE.md](UPGRADE.md).

## Von 0.10 auf 0.11

Hebe die Anwendung zuerst auf laravel-rust 0.7, wie dessen `docs/upgrade.md` es beschreibt, und diese Abhängigkeit im
selben Schritt auf `0.11`: Eine Anwendung auf laravel-rust 0.7 kann kein Paket für 0.5 nutzen.

- **Traditionelles Chinesisch.** `zh-TW` und `zh-HK` lesen `lang/zh-Hant.json` und nicht mehr `lang/zh.json`, auf den
  Seiten wie auf dem Server. Ohne diese Datei bekommen diese Besucher die Rückfallsprache; lege sie an, wenn du solche
  Besucher hast.
- **Regionen mit gemeinsamer Oberform.** Die Seiten lesen jetzt für `pt-AO` zuerst `lang/pt-PT.json`, für `es-MX`
  `lang/es-419.json` und für `en-GB` `lang/en-001.json`, erst danach `pt`, `es` und `en`. Ohne eine solche Datei ändert
  sich nichts.
- **Eigene deutsche Meldungen.** Steht eine der vier neuen Meldungen schon in deiner `lang/de.json`, gewinnt weiter
  deine.

Sonst ändert sich nichts: Das Paket hat keine Tabellen, keine Routen und keinen `:ui`-Befehl.

## Von 0.9 auf 0.10

Eine Anwendung, die Englisch anbietet, startet nicht mehr mit einer anderen Rückfallsprache. Entferne die Einstellung
vor dem Ausrollen aus der `.env` und aus der Umgebung des Servers:

| Vorher | Nachher |
| --- | --- |
| `APP_FALLBACK_LOCALE=de`, mit Englisch unter den Sprachen | kein `APP_FALLBACK_LOCALE`; der Vorgabewert ist `en` |
| `APP_FALLBACK_LOCALE=en` | geht wie bisher und kann auch weg |
| `APP_FALLBACK_LOCALE=de`, ohne Englisch, etwa `APP_LOCALES=de,fr` | geht wie bisher |

Englisch wird angeboten, wenn es in `APP_LOCALES` steht oder, ohne diese Liste, wenn es Texte hat, in `lang/en.json`
oder in Gruppen in `lang/en/`, oder `APP_LOCALE` auf `en` steht. Regionales Englisch wie `en-GB` zählt auch.

Die Meldung beim Start nennt die Einstellung, ihren Wert und die Abhilfe:

```text
with APP_FALLBACK_LOCALE=de, English visitors would read that language: remove the setting, and a text without a translation stays English
```

Der Schlüssel eines Textes ist sein Englisch, also lässt `lang/en.json` weg, was Englisch genauso sagt wie der
Schlüssel. Bisher lasen englische Besucher überall dort die Übersetzung der Rückfallsprache.

## Von 0.8 auf 0.9

Laravel for Rust übersetzt jetzt selbst, mit `laravel::lang`; dieses Paket entscheidet, in welche Sprache. Deine
Übersetzungsdateien bleiben, wo sie sind: Der Text einer Gruppe behält seinen Schlüssel, das meiste ist also Suchen und
Ersetzen.

1. **Übersetze mit `laravel::lang`.** Mit `use laravel::lang;`:

   | Vorher | Nachher |
   | --- | --- |
   | `trans("app.title")` | `lang::get!("app.title")` |
   | `trans_with("app.hello", [("name", name)])` | `lang::get!("app.hello", name = name)` |
   | `trans_choice("app.roles", n, ())` | `lang::choice!(n, "app.roles", "app.roles", count = number(n))` |
   | `t("app.title")` in einem Template | `__("app.title")` |
   | `t_choice("app.roles", n)` in einem Template | `trans_choice(n, "app.roles", "app.roles")` |

   `number` ist `laravel_rust_localization::number`; ohne es steht `:count` da, wie Rust Zahlen schreibt. `lang::get!`
   geht auch in Jobs und Befehlen und bricht außerhalb der Anwendung ab.
2. **Hülle feste Texte in `invalid!` und `InvalidInput` ein.** Laravel übersetzt seine Regeln, `.message(…)` und
   `field.reject(…)` selbst, aber keinen Text, den du in die Fehler schreibst: `invalid!(name => lang::get!("Taken."))`.
   Bisher erkannte dieses Paket einen solchen Text nachträglich.
3. **Validierungstexte gehen nach Laravels englischem Text**, nicht nach dem Namen der Regel. Die deutschen bringt
   dieses Paket mit. Einen eigenen Wortlaut verschiebst du von `lang/de/validation.json` nach `lang/de.json`:
   Aus `"required": "…"` wird `"The :attribute field is required.": "…"`, und die Feldnamen unter `attributes` gehen nach
   ihrer Bezeichnung, `"first_name"` als `"first name"`. `add_validation_template`, `translate_validation` und
   `bundled_validation` entfallen.
4. **Eine Sprache im Profil.** `Scope` entfällt. Implementiere `PrefersLocale` für den Benutzer und rufe in der
   Middleware `switch_to_locale_of(&user).await?` vor `next.run(request)` auf. Für einen eigenen Task gibt es nichts
   mitzunehmen: `laravel::task::spawn` behält die Sprache.
5. **Inertia.** Aus `inertia::shared(&["app", "nav"])` wird `inertia::shared().await?`. `translations` ist jetzt flach:
   Die Seite liest `translations['app.title']`, nicht `translations.app.title`, die Funktion zum Nachschlagen wird also
   `translations[key] ?? key`. **Jeder Text in deinem `lang`-Ordner geht jetzt an den Browser**, nicht nur die genannten
   Gruppen: Nimm vor dem Upgrade heraus, was ein Besucher nicht lesen darf.
6. **Einstellungen.** `default_locale` und `fallback_locale` sind Laravels `APP_LOCALE` und `APP_FALLBACK_LOCALE`. Der
   Ordner ist immer `lang`: `LANG_PATH` und `lang_path` entfallen.
7. **Eigene Verdrahtung.** `DetectLocale::new` nimmt nur den `Detector`, `Detector::new` die Standardsprache als zweites
   Argument. `Translator`, `Catalog`, `Params`, `Count`, `ValidationTranslator`, `current_locale` und
   `Locale::{parent, chain, language_only, plural_forms}` haben hier keinen Nachfolger.

Danach ziehst du die Texte in Ruhe um, vor 1.0: siehe
[Moving from groups](https://docs.rs/laravel-rust-localization/latest/laravel_rust_localization/#moving-from-groups).

## Von 0.7 auf 0.8

Hebe die Anwendung zuerst auf laravel-rust 0.5, wie dessen `docs/upgrade.md` es beschreibt, und diese Abhängigkeit im
selben Schritt auf `0.8`: Eine Anwendung auf laravel-rust 0.5 kann kein Paket für 0.4 nutzen.

- **Eine `lang/<locale>.json` enthält keine Gruppen.** Laravel for Rust 0.5 liest diese Datei selbst und erlaubt darin
  nur Texte und Pluralformen. Verschiebe jede Gruppe in eine eigene Datei: `{"nav": {"home": "Home"}}` in
  `lang/en.json` wird `{"home": "Home"}` in `lang/en/nav.json`, der Schlüssel bleibt `nav.home`. Das Paket nennt jede
  Gruppe, die es beim Laden der Übersetzungen noch findet. Dateien in `lang/<locale>/` bleiben, wie sie sind.

## Von 0.6 auf 0.7

Hebe die Anwendung zuerst auf laravel-rust 0.4, wie dessen `docs/upgrade.md` es beschreibt, und diese Abhängigkeit im
selben Schritt auf `0.7`: Eine Anwendung auf laravel-rust 0.4 kann kein Paket für 0.3 nutzen. Die Übersetzungsdateien,
die Funktionen und die Validierungsmeldungen des Frameworks, die das Paket übersetzt, bleiben gleich.

## Von 0.5 auf 0.6

- **`translations_once` ist standardmäßig an.** Inertia-Seiten bekommen die Übersetzungen einmal je Sprache und
  Version der Texte. Lass das Sprachmenü nach dem Wechsel der Sprache den Prefetch-Cache von Inertia leeren, wie
  [Translations once](https://docs.rs/laravel-rust-localization/latest/laravel_rust_localization/#translations-once) zeigt:

  ```tsx
  <Form action={updateLocale()} onSuccess={() => router.flushAll()}>
  ```

  Ohne das Leeren kann eine vor dem Wechsel vorgeladene Seite ganz ohne Texte kommen. Ein Menü, das nicht leeren
  kann, schaltet die Einstellung mit `localization.translations_once = false` aus.
- **`Scope::with_locale` bleibt bei den Sprachen, die die Anwendung anbietet.** Es gleicht die Sprache ab wie
  `negotiate`, `de-AT` ergibt also `de`, und eine Sprache, die die Anwendung nicht anbietet, lässt den Scope in seiner
  bisherigen Sprache. Bisher lief die Anfrage in dieser Sprache, ohne eigene Texte. Eine Middleware, die vor
  `with_locale` selbst `negotiate` aufrief, kann die Sprache des Benutzers direkt übergeben; Code, der auf eine Sprache
  außerhalb von `APP_LOCALES` umstellen wollte, nimmt sie dort auf.

## Von 0.4 auf 0.5

- **`?lang=` setzt kein Cookie mehr.** Eine Sprache im Query-Parameter gilt nur für ihre eigene Anfrage, damit ein
  Link von anderswo die Sprache eines Besuchers nicht dauerhaft ändert. Wo Besucher eine Sprache wählen, ruft der
  Handler `remember_locale(&locale)` auf: Die Middleware antwortet dann mit dem Cookie, wie bisher nach `?lang=`.
  Siehe [Keeping a visitor's choice](https://docs.rs/laravel-rust-localization/latest/laravel_rust_localization/#keeping-a-visitors-choice). Das Feld `remember` entfällt;
  Code, der `localization.remember = false` setzt, streicht die Zeile.
- **`LocalizationConfig`, `Detected` und `Source` sind `#[non_exhaustive]`.** Einstellungen und Quellen können in einer
  Minor-Version dazukommen. Ändere die Felder der Konfiguration, die `with_localization_config` dir gibt, oder die von
  `LocalizationConfig::default()`, statt die Struktur als Literal zu schreiben; ein `match` auf `Source` bekommt einen
  Platzhalter-Arm.

## Von 0.3 auf 0.4

Für eine Anwendung, die keinen Textsatz nennt, ändert sich nichts. Die Konfiguration hat ein neues Feld, `sets`: Code, der eine `LocalizationConfig` mit allen Feldern ausgeschrieben baut, ergänzt `sets: Vec::new()`, und einer mit `..LocalizationConfig::default()` braucht keine Änderung. Um die Texte eines Teils, den ein Build weglassen kann, getrennt zu halten, siehe [Text sets](https://docs.rs/laravel-rust-localization/latest/laravel_rust_localization/#text-sets).

## Von 0.2 auf 0.3

Hebe die Anwendung zuerst auf laravel-rust 0.3, wie dessen `docs/upgrade.md` es beschreibt, und diese Abhängigkeit im selben Schritt auf `0.3`: Eine Anwendung auf laravel-rust 0.3 kann kein Paket für 0.2 nutzen. Die Übersetzungsdateien, die Funktionen und die Validierungsmeldungen des Frameworks, die das Paket übersetzt, bleiben gleich.

`:count` wird jetzt geschrieben, wie die Sprache der Nachricht Zahlen schreibt: im Deutschen `1.000` und `2,5`, wo es `1000` und `2.5` war. Ein Test, der den alten Text erwartet, ändert sich mit. Im Browser kopiere [`js/choose.ts`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/choose.ts) neu und fülle `:count` mit dessen `written`, damit die Seite ihn wie der Server schreibt.

## Von 0.1 auf 0.2

### Übersetzungsdateien: Objekte aus Pluralformen sind jetzt Pluralnachrichten

Ein Objekt, dessen Namen alle CLDR-Pluralformen (`zero`, `one`, `two`, `few`, `many`, `other`) oder genaue Zahlen (`=0`) sind und dessen Werte Texte sind, wird als eine Pluralnachricht gelesen, nicht mehr als Gruppe von Schlüsseln:

```json
{"roles": {"one": ":count Rolle", "other": ":count Rollen"}}
```

- In 0.1 waren das zwei Schlüssel, `roles.one` und `roles.other`. Jetzt ist es ein Schlüssel, `roles`: Wähle seinen Text mit `trans_choice("roles", count, ())` oder `Translator::choice`; `trans("roles")` gibt die Form `other`. Such in deinem Code nach Schlüsseln, die auf `.one`, `.other`, `.few` und so weiter enden.
- Jede Sprache muss genau die Formen angeben, die sie nutzt, sonst startet die Anwendung nicht, und die Meldung nennt Datei, Schlüssel, Sprache und Form. Englisch und Deutsch nutzen `one` und `other`; `Locale::plural_forms` zählt die jeder Sprache auf.
- Im Client tragen die exportierten Übersetzungen das Objekt wie bisher, `translations.roles.one` liest sich also weiter; nach einer Zahl wählst du stattdessen mit [`js/choose.ts`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/choose.ts).
- Ein Test, der die Schlüssel zweier Sprachen vergleicht, muss so ein Objekt als einen Schlüssel behandeln: Polnisch gibt `few` und `many` an, wo Deutsch es nicht tut. Eine Pluralnachricht aus einer Fallback-Sprache trägt diese unter `@locale`; auch das dort überspringen.

### `LocalizationConfig::problems` entfällt

Es ist seit 0.1.1 leer: Das Framework meldet eine Variable, die keine Sprache ist, selbst beim Start. Entferne die Aufrufe.

### Die Konfiguration ist ein Abschnitt des Frameworks

`LocalizationConfig` leitet `Section` des Frameworks ab. Felder, Standardwerte und Variablen sind unverändert, `with_localization_config` und `config.get::<LocalizationConfig>()` funktionieren wie bisher. `LocalizationConfig::from_env` kommt jetzt aus dem Derive und liest dieselben Variablen.

### Neu, ohne Änderung bei dir

- `trans_choice`, `Translator::choice`, der Typ `Count` und die View-Funktion `t_choice`.
- `Locale::plural_forms`.
- Die Zusammenfassung einer JSON-Validierungsantwort wählt `validation.summary.more_errors` nach der Zahl der weiteren Fehler. Überschreibst du sie in deinen Sprachdateien, schreib sie als Pluralnachricht.

## Von 0.1.0 auf 0.1.1

Nichts zu ändern. `LocalizationConfig::problems` ist veraltet und immer leer.
