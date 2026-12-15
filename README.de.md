# Laravel Rust Localization

Jeder Ordner unter `lang/` mit Übersetzungsdateien ist eine Sprache, die deine Anwendung anbietet. Besucher bekommen die, nach der ihr Browser fragt, sonst die Standardsprache: Englisch oder die Sprache aus `APP_LOCALE`. Ein Ordner dazu bietet eine Sprache an, ein gelöschter nimmt sie weg; die Standardsprache bleibt immer.

Übersetzungen, Spracherkennung und übersetzte Validierungsmeldungen für Anwendungen mit [Laravel for Rust](https://laravel.com/rust/docs).

Dies ist ein Community-Paket. Es wird nicht von Laravel gemacht, gepflegt oder empfohlen. English: [README.md](README.md).

**Frühe Version.** Dieses Paket ist jung, seine API kann sich bis 1.0 noch ändern. Die Versionen folgen semver: Eine Änderung, die bestehenden Code bricht, kommt mit einer neuen Minor-Version (0.x), einem Eintrag in CHANGELOG.md und den Schritten dazu in [UPGRADE.de.md](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/UPGRADE.de.md). Es ist bereits in einer echten Anwendung im Einsatz. Sicherheitslücken bitte vertraulich melden, wie in [SECURITY.md](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/SECURITY.md) beschrieben.

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"en".parse().unwrap(), None, r#"{"greeting": "Hello, :name!"}"#).unwrap();
catalog.add_json(&"de".parse().unwrap(), None, r#"{"greeting": "Hallo, :name!"}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();

let german: Locale = "de-AT".parse().unwrap();
assert_eq!(translator.translate(&german, "greeting", [("name", "Ada")]), "Hallo, Ada!"); // de-AT fällt auf de zurück
```

- **Eine Rückfallkette.** `de-AT` fällt auf `de` zurück, dann auf einen eigenen Rückfall, dann auf die Rückfallsprache. Ein fehlender Schlüssel liefert den Schlüssel selbst oder das, was du festlegst.
- **Spracherkennung.** Aus einem Query-Parameter, einem Cookie oder dem Header `Accept-Language`, mit Blick auf die Schrift: Ein taiwanischer Browser bekommt traditionelles Chinesisch, kein vereinfachtes.
- **Übersetzte Validierungsmeldungen.** Die Validierungsfehler des Frameworks erscheinen in der Sprache des Besuchers. Englisch und Deutsch sind dabei.
- **Views und Inertia.** `t()`, `locale()` und `dir()` in `MiniJinja`-Templates, und Übersetzungen für Inertia-Seiten.
- **Sicher bei fremder Eingabe.** Sprach-Tags, `Accept-Language`-Header, Übersetzungsdateien und das Erkennen von Validierungsmeldungen haben alle eine Obergrenze.

## Herkunft

Dieses Paket begann als Kopie von [`laravel-localization`](https://github.com/RanaMoizHaider/laravel-localization) 0.1.0 von Moiz Haider, veröffentlicht unter der MIT-Lizenz, deren Hinweis in `LICENSE` erhalten ist. Gegenüber dem Original läuft es auf `laravel-rust` 0.3, lässt übersetzte Routen weg und bringt Validierungsmeldungen nur auf Englisch und Deutsch mit. Siehe `CHANGELOG.md`.

## Voraussetzungen

- Rust 1.99 oder neuer
- `laravel-rust` 0.3
- Keine Datenbank: Übersetzungen liegen in Dateien.

| Feature | Standard | Was es tut |
| --- | --- | --- |
| `inertia` | ja | Fügt `inertia::shared` hinzu. |
| `minijinja` | ja | Fügt `t`, `t_choice`, `locale` und `dir` zu `MiniJinja`-Views hinzu. |

## 1. Installieren

```sh
cargo add laravel-rust-localization
```

## 2. Den Provider registrieren

Eine Zeile am Application-Builder:

```rust
use laravel::Application;
use laravel_rust_localization::LocalizationExt;

Application::configure()
    .with_localization()
    // ...
```

## 3. Migrieren

Nichts zu migrieren: Übersetzungen liegen in Dateien, nicht in der Datenbank.

## 4. Benutzer anbinden

Freiwillig. Das Paket nimmt die Sprache aus der Anfrage. Wählen deine Benutzer eine Sprache in ihrem Profil, führe eine eigene Middleware innerhalb der Sprach-Middleware aus und stelle den Scope der Anfrage auf ihre Wahl um:

```rust
use laravel_rust_localization::{Locale, Scope};

#[middleware]
async fn profile_locale(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let (Some(user), Some(scope)) = (auth.user().await?, Scope::current()) else {
        return Ok(next.run(request).await);
    };
    let Some(chosen) = user.locale.as_deref().and_then(|tag| Locale::parse(tag).ok()) else {
        return Ok(next.run(request).await);
    };

    Ok(scope.with_locale(chosen).run(next.run(request)).await)
}
```

`with_locale` gleicht die Wahl mit den Sprachen ab, die die Anwendung anbietet, wie den Header des Browsers: `de-AT` ergibt `de`, und eine Sprache, die die Anwendung nicht anbietet, lässt die Anfrage in der erkannten Sprache. Es behält den Rest des Scopes: `translations_once` gilt weiter, und `Content-Language` nennt die Sprache des Benutzers; stellen mehrere Middlewares um, gewinnt die letzte. Ein mit `Scope::new` neu gestarteter Scope kennt weder die angebotenen Sprachen noch `translations_once`.

Eine E-Mail an jemand anderen gehört in dessen Sprache, nicht in die Sprache dessen, dessen Anfrage sie auslöst. Implementiere `PrefersLocale` für deinen Benutzer und sende mit `in_locale_of`; das geht in einer Anfrage, einem Job und einem Konsolenbefehl gleich:

```rust
use laravel_rust_localization::{Locale, PrefersLocale, in_locale_of};

impl PrefersLocale for User {
    fn preferred_locale(&self) -> Option<Locale> {
        self.locale.as_deref()?.parse().ok()
    }
}

in_locale_of(&user, mail::to(&user.email).send(ResetPassword { url })).await?;
```

Die Vorliebe wird wie `Accept-Language` mit den angebotenen Sprachen abgeglichen, `de-AT` findet also `de`; ohne Vorliebe oder mit einer, die du nicht anbietest, gilt die Standardsprache.

## 5. Was nur deine Anwendung weiß

Deine Übersetzungsdateien unter `lang/` und die englischen Meldungen deiner eigenen Validierungsregeln (siehe [Eigene Regeln](#eigene-regeln)).

## 6. Einschalten

Den Provider zu registrieren genügt. Das Paket hat kein Menü und keinen Feature-Flag: Die Ordner unter `lang/` bestimmen, welche Sprachen es gibt, und jede Anfrage bekommt eine davon.

## Übersetzungsdateien

```text
lang/
  en.json                 {"Welcome": "Welcome", "nav": {"home": "Home"}}    Schlüssel: Welcome, nav.home
  en/
    messages.json         {"greeting": "Hello, :name!"}                       Schlüssel: messages.greeting
    validation.json       {"attributes": {"email": "email address"}}          Schlüssel: validation.attributes.email
  de.json
  de/messages.json
```

- **`lang/<sprache>.json`** enthält Schlüssel, wie sie sind. Verschachtelte Objekte werden zu Schlüsseln mit Punkt, `{"nav": {"home": "Home"}}` ist also `nav.home`. Ein Schlüssel kann auch ein ganzer Satz sein: `{"Welcome to our site": "Willkommen auf unserer Seite"}`.
- **`lang/<sprache>/<gruppe>.json`** ist eine Gruppe: Ihre Schlüssel bekommen den Namen der Gruppe vorangestellt, so wie `lang/en/messages.json` ein `messages.`.
- Eine Sprache darf `pt-BR` oder `pt_BR` heißen. Ein Ordner oder eine Datei, die keine Sprache ist, wird übersprungen, und ein fehlendes `lang`-Verzeichnis ist in Ordnung.
- Ein Ordner ist nur dann eine Sprache, wenn er eine Übersetzungsdatei enthält. Ein leerer Ordner, einer mit nur anderen Dateien und ein versteckter Ordner wie `.git` sind es nicht. Eine Datei ohne Schlüssel, `{}`, zählt.
- Eine Datei, die kein gültiges JSON ist oder einen Wert hat, der weder Text noch eine Gruppe von Texten ist, hält die Anwendung beim Start an und nennt Datei und Schlüssel.

Das Verzeichnis ist `lang` in deinem Projekt oder `LANG_PATH`.

### Textsätze

Ein Teil deiner Anwendung, den ein Build weglassen kann, etwa ein Modul hinter einem Cargo-Feature, legt seine Texte in einen **Satz**: einen Ordner in jeder Sprache, `lang/<sprache>/<satz>/<gruppe>.json`. Ein Satz wird nur geladen, wenn die Anwendung ihn einschließt, und dann sind seine Schlüssel dieselben wie die einer Gruppe direkt in `lang/<sprache>/`: `lang/de/notes/app.json` ergänzt `app.`, ein Satz kann also jede Gruppe ergänzen.

```text
lang/
  de/
    app.json              {"title": "Meine App"}       Schlüssel: app.title
    notes/
      app.json            {"notes": {"title": "Notizen"}} Schlüssel: app.notes.title, nur mit dem Satz `notes`
```

```rust
Application::configure()
    .with_localization_config(|localization| {
        #[cfg(feature = "notes")]
        localization.include("notes");
    })
```

Ein Build ohne das Feature hat keinen Text des Satzes, ein Test deiner Übersetzungen sieht also keinen Text, den nur der weggelassene Teil braucht. Ein Text eines Satzes ersetzt denselben Schlüssel der Dateien, die vor ihm geladen wurden. Ein Satz, den keine Sprache hat, etwa ein vertippter, oder ein Name, der kein schlichter Ordnername ist, hält die Anwendung beim Start an. Ein Satz, den nur manche Sprachen haben, stört den Start nicht: In den anderen fehlen seine Schlüssel wie jeder andere fehlende, sie zeigen also den Text der Fallback-Sprache, oder den nackten Schlüssel, wo auch der fehlt. Eine Sprache gilt als angeboten, sobald sie Texte hat, auch die eines eingeschlossenen Satzes: Ein Ordner `lang/fr/` mit nur `lang/fr/notes/` macht Französisch wählbar, sobald `notes` eingeschlossen ist, obwohl sonst kaum etwas übersetzt ist.

### Platzhalter

Ein Platzhalter ist ein Doppelpunkt und ein Name. Für einen Wert namens `name`:

| Geschrieben | Wird zu |
| --- | --- |
| `:name` | der Wert, wie er ist: `ada lovelace` |
| `:Name` | mit großem Anfangsbuchstaben: `Ada lovelace` |
| `:NAME` | in Großbuchstaben: `ADA LOVELACE` |

Ein Platzhalter ohne Wert bleibt stehen, `Time: 10:30` bleibt also unberührt. Die Vorlage wird einmal gelesen, ein Wert, der zufällig `:etwas` enthält, wird nie noch einmal ersetzt.

### Pluralformen

Ein Text, der von einer Zahl abhängt, gibt einen Text für jede Pluralform seiner Sprache an, unter den Namen aus CLDR, und kann Texte für genaue Zahlen hinzufügen:

```json
{
    "roles": {"=0": "Keine Rollen", "one": ":count Rolle", "other": ":count Rollen"}
}
```

```json
{
    "roles": {"one": ":count rola", "few": ":count role", "many": ":count ról", "other": ":count roli"}
}
```

Jede Sprache gibt genau die Formen an, die sie nutzt: Englisch und Deutsch `one` und `other`, Französisch `one`, `many` und `other`, Polnisch `one`, `few`, `many` und `other`, Arabisch alle sechs (`zero`, `one`, `two`, `few`, `many`, `other`), Japanisch nur `other`. `Locale::plural_forms` zählt sie auf. Fehlt eine Form oder steht eine da, die die Sprache nicht nutzt, startet die Anwendung nicht, und die Meldung nennt Datei, Schlüssel, Sprache und Form:

```text
invalid translation file lang/pl/app.json: `app.roles` in pl lacks the plural form `few`, `many` (pl uses one, few, many, other)
```

Die Regeln sind die von CLDR, eingebaut in `icu_plurals`. Bringt ein Update davon ein neueres CLDR, das einer Sprache eine weitere Form gibt, nennt die Anwendung die fehlende Form beim Start; deine Tests laden die Übersetzungen auch, dort fällt es also zuerst auf.

Ein Objekt ist eine Pluralnachricht, wenn alle seine Namen Pluralformen oder genaue Zahlen (`=0`, `=12`) und alle seine Werte Texte sind; jedes andere Objekt ist eine Gruppe von Schlüsseln. Ein einfacher Text geht auch: Er gilt für jede Zahl, wie in einer Sprache ohne Pluralformen.

Laravel schreibt Pluralformen als `"{0} Keine Rollen|{1} :count Rolle|[2,*] :count Rollen"`, eine Liste, deren Positionen Laravels eigener Sprachtabelle folgen. Dieses Paket folgt stattdessen dem Unicode-Standard, wie ICU `MessageFormat` und `Intl.PluralRules` im Browser: Die Formen haben Namen, die Regeln kommen über ICU4X aus CLDR, und Server und Browser wählen für dieselbe Zahl dieselbe Form.

### Rückfälle

Für `de-AT` wird ein Schlüssel in `de-AT` gesucht, dann in `de`, dann in einem eigenen Rückfall aus `TranslatorBuilder::fallback`, dann in der Rückfallsprache (`en`) und deren Eltern. Die erste Sprache mit dem Schlüssel gewinnt.

### Fehlende Schlüssel

Ein Schlüssel, den es nirgends in der Kette gibt, kommt unverändert zurück, eine Seite bricht also nie. Um sie zu finden, gib dem Translator eine Funktion:

```rust
use laravel_rust_localization::Translator;

let translator = Translator::builder()
    .on_missing(|locale, key| Some(format!("[{locale}] {key}")))
    .build();

assert_eq!(translator.translate(&"en".parse().unwrap(), "no.such.key", ()), "[en] no.such.key");
```

## Übersetzen

In einer Anfrage nutzen `trans`, `trans_with` und `locale` die Sprache des Besuchers:

```rust
use laravel_rust_localization::{trans, trans_with};

let title = trans("messages.welcome");
let greeting = trans_with("messages.greeting", [("name", user.name.as_str())]);
```

Anderswo, etwa in einem Job der Warteschlange oder einem Konsolenbefehl, gibt es keinen Besucher: `locale()` ist deine Standardsprache (`APP_LOCALE`), und `trans` liefert den Schlüssel. Nimm einen `Translator` und gib die Sprache mit:

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"en".parse().unwrap(), Some("mail"), r#"{"subject": "Your receipt, :name"}"#).unwrap();
catalog.add_json(&"de".parse().unwrap(), Some("mail"), r#"{"subject": "Ihre Quittung, :name"}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();

let customer_locale: Locale = "de-CH".parse().unwrap();
assert_eq!(translator.translate(&customer_locale, "mail.subject", [("name", "Ada")]), "Ihre Quittung, Ada");
```

Der `Translator` ist ein Service, Code bekommt ihn mit `laravel::resolve::<Translator>()`. Er lässt sich billig klonen und sicher zwischen Threads teilen.

### Nach einer Zahl wählen

`trans_choice` und `Translator::choice` wählen den Text einer Pluralnachricht nach einer Zahl, wie Laravels `trans_choice`, und setzen sie für `:count` ein:

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"de".parse().unwrap(), None, r#"{"roles": {"=0": "Keine Rollen", "one": ":count Rolle", "other": ":count Rollen"}}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();
let de: Locale = "de".parse().unwrap();

assert_eq!(translator.choice(&de, "roles", 0, ()), "Keine Rollen");
assert_eq!(translator.choice(&de, "roles", 1, ()), "1 Rolle");
assert_eq!(translator.choice(&de, "roles", 2.5, ()), "2,5 Rollen");
```

Die Zahl kann jede Ganz- oder Gleitkommazahl sein, oder eine ausgeschriebene mit `Count::parse("1.0")`, die die Stellen behält, die eine Gleitkommazahl verliert: Im Englischen ist `1.0` „1.0 roles“, `1` „1 role“. `:count` ist die Zahl, wie die Sprache der Nachricht Zahlen schreibt, aus CLDR wie `Intl.NumberFormat` im Browser: `1,234.5` im Englischen, `1.234,5` im Deutschen. Gib `count` unter den Parametern mit, um sie selbst zu schreiben. Eine genaue Form wie `=0` geht den Pluralformen vor. Eine Nachricht, die über einen Fallback gefunden wird, wird nach den Regeln der Sprache gewählt, in der sie geschrieben ist. `trans` und `translate` geben die Form `other` einer Pluralnachricht.

## Spracherkennung

Die Middleware `DetectLocale` läuft bei jeder Anfrage. Sie fragt diese Quellen der Reihe nach, und die erste, die eine **unterstützte** Sprache nennt, gewinnt:

| Quelle | Beispiel | Hinweise |
| --- | --- | --- |
| Query-Parameter | `?lang=de` | Nur für diese Anfrage. Abgeglichen wie `Accept-Language`, `?lang=de-AT` findet also `de`. |
| Cookie | `locale=de` | Die Wahl des Besuchers, gemerkt mit `remember_locale`. |
| `Accept-Language` | `de-AT,de;q=0.9,en;q=0.8` | Die Einstellungen des Browsers. |

Passt keine, gilt die Standardsprache. Die Antwort bekommt `Content-Language` (außer ein Handler setzt einen eigenen) und `Vary: Accept-Language` und `Vary: Cookie` für die Quellen, die entscheiden können, damit ein Cache nicht einem Besucher die Sprache eines anderen liefert.

### Die Wahl eines Besuchers merken

Eine Sprache im Query-Parameter gilt nur für ihre eigene Anfrage: Ein Link von anderswo kann die Sprache eines Besuchers nicht dauerhaft ändern. Wo ein Besucher eine Sprache wählt, etwa in einem Sprachmenü, merkt `remember_locale` sie für seinen Browser. Die Middleware antwortet mit dem Cookie, außer die Antwort ist ein Fehler (`4xx` oder `5xx`); eine Weiterleitung, die übliche Antwort eines Sprachmenüs, behält die Wahl. Sie behält die unterstützte Sprache, zu der die Wahl passt, etwa `de` für `de-AT`, und nichts für eine Sprache, die die Anwendung nicht spricht:

```rust
use laravel_rust_localization::{Locale, remember_locale};

async fn update(Valid(chosen): Valid<ChosenLanguage>) -> laravel::Result<Redirect> {
    if let Ok(locale) = Locale::parse(&chosen.locale) {
        remember_locale(&locale);
    }

    Ok(Redirect::back())
}
```

Setze das Cookie `locale` nicht selbst: Die `web`-Gruppe verschlüsselt jedes Cookie, das ein Handler setzt, und die Middleware, die vor dem Entschlüsseln durch die Gruppe läuft, könnte es nicht mehr lesen. Darum setzt es die Middleware, außerhalb der Gruppe.

Um zur Sprache des Browsers zurückzukehren, etwa über einen Eintrag „Sprache des Browsers" im Menü, rufe stattdessen `forget_locale()` auf: Die Middleware entfernt das Cookie, auf demselben Pfad, auf dem sie es gesetzt hat, wieder außer die Antwort ist ein Fehler. Ruft eine Anfrage beides auf, zählt der letzte Aufruf.

### Welche Sprachen unterstützt sind

Die Sprachen mit Übersetzungen in deinem `lang`-Verzeichnis, dazu die Standardsprache, die auch ohne eigenen Ordner bleibt. Die mitgelieferten Validierungstexte fügen keine Sprachen hinzu. Um weniger anzubieten, liste sie auf:

```env
APP_LOCALES=en,de
```

Die Liste schränkt die Ordner nur ein. Jede Sprache darin braucht eigene Übersetzungen, und die Standardsprache (`APP_LOCALE`) muss dabei sein. Sonst startet die Anwendung nicht und sagt, was falsch ist:

```text
APP_LOCALES lists `fr`, but `lang/fr` has no translations
APP_LOCALE=de is missing from APP_LOCALES=en
```

Mit nur einer Sprache gibt es nichts zu wählen. Jede Anfrage bekommt sie, was auch immer Query, Cookie oder Browser sagen, die Antwort variiert nicht danach, und die Inertia-Prop `localeSwitcher` ist `false`, sodass Seiten ihren Sprachumschalter ausblenden.

### Abgleich von `Accept-Language`

`negotiate` gibt es auch für sich:

```rust
use laravel_rust_localization::{Locale, negotiate};

let supported: Vec<Locale> = ["en", "de", "zh-Hans", "zh-Hant"].iter().map(|tag| tag.parse().unwrap()).collect();
let pick = |header| negotiate(header, &supported).map(|locale| locale.tag());

assert_eq!(pick("de-AT,de;q=0.9,en;q=0.8").as_deref(), Some("de"));
assert_eq!(pick("zh-TW").as_deref(), Some("zh-Hant")); // traditionell, nie vereinfacht
assert_eq!(pick("fr,ja").as_deref(), None);
```

Einträge kommen nach Gewicht dran, dann in der Reihenfolge, in der der Browser sie schickt. Dieselbe Sprache gewinnt, dann dieselbe Sprache und Schrift mit der nächstgelegenen Region. `q=0` schließt eine Sprache aus, `*` beendet die Suche, kaputte Einträge werden übersprungen, und ein feindseliger Header wird bei einer vernünftigen Länge abgeschnitten.

### Der Scope der Anfrage und eigene Tasks

Die Middleware hält die Sprache in einem task-lokalen `Scope`, gleichzeitige Anfragen sehen also nie die Sprache der anderen. Ein Task, den du selbst startest, erbt ihn nicht. Gib ihn mit:

```rust
use laravel_rust_localization::Scope;

let scope = Scope::current();
laravel::task::spawn(async move {
    let work = async { send_receipt().await };
    match scope {
        Some(scope) => scope.run(work).await,
        None => work.await,
    }
});
```

## Validierungsmeldungen

Das Framework formuliert seine Validierungsfehler auf Englisch. Dieses Paket übersetzt sie: Wer `Accept-Language: de` schickt, bekommt

```json
{ "errors": { "email": ["Das Feld E-Mail-Adresse muss eine gültige E-Mail-Adresse sein."] } }
```

Eine JSON-Anfrage bekommt weiter ihr `422`, ein Formular im Browser weiter seine Weiterleitung mit Fehlern und Eingaben, jetzt in der Sprache des Besuchers.

Englisch und Deutsch sind für alle Regeln des Frameworks **dabei**. Überschreibe jede davon in `lang/<sprache>/validation.json`:

```json
{
  "required": ":attribute fehlt.",
  "attributes": { "email": "E-Mail-Adresse", "first_name": "Vorname" }
}
```

`attributes` übersetzt die Feldnamen, die in `:attribute` eingesetzt werden: nach dem Pfad des Felds (`first_name` oder `address.city`) oder nach dem Namen, wie die englische Meldung ihn schrieb (`first name`).

### Wie es funktioniert und was es nicht anfasst

Das Framework behält keine Regelnamen, sobald ein Fehler gebaut ist, es gibt also nichts, wonach man eine Übersetzung suchen könnte. Dieses Paket kennt die englische Vorlage jeder eingebauten Regel, erkennt, welche eine Meldung erzeugt hat, nimmt die Werte heraus und schreibt sie mit der übersetzten Vorlage neu. Deshalb:

- **Eine Meldung, die deine Anwendung selbst geschrieben hat, bleibt unberührt.** Übersetzt wird nur Text, der zu einer bekannten Vorlage passt.
- **Auch die Zusammenfassung ist übersetzt.** Das oberste `message` einer JSON-Antwort ist der erste Fehler und wie viele folgen, so wie das Framework es auf Englisch schreibt: `Das Feld name ist erforderlich. (und 1 weiterer Fehler)`. Der Wortlaut steht unter `validation.summary` und lässt sich je Sprache ändern; `ValidationTranslator::summary` baut ihn für eigene Antworten.
- **Regeln mit demselben englischen Text teilen sich eine Übersetzung.** `exists`, `selected`, `one_of` und `not_one_of` sagen alle „The selected :attribute is invalid.“, eine Übersetzung gilt für alle. Überschreiben kannst du sie unter jedem dieser Namen.
- **Andere Sprachen** fallen für eine Regel ohne Übersetzung auf den englischen Wortlaut zurück.

### Eigene Regeln

Sag dem Translator die englische Meldung einer Regel, die du geschrieben hast, und lege ihre Übersetzungen unter `validation.<name>` ab:

```rust
Application::configure()
    .with_localization_config(|localization| {
        localization.add_validation_template("no_spaces", "The :attribute field must not contain spaces.");
    })
```

```json
// lang/de/validation.json
{ "no_spaces": "Das Feld :attribute darf keine Leerzeichen enthalten." }
```

Um das Ganze abzuschalten, setze `translate_validation = false`.

## Views

Mit dem Feature `minijinja` fügt der Provider deinen Templates diese hinzu:

```jinja
<html lang="{{ locale() }}" dir="{{ dir() }}">

{{ t("messages.greeting", name=user.name) }}
{{ t_choice("messages.roles", roles|length) }}
```

`t` und `t_choice` nehmen ihre Platzhalter als benannte Argumente. `dir()` ist `rtl` für Arabisch, Hebräisch, Persisch und ähnliche, sonst `ltr`. Die Ausgabe wird escapt wie jeder andere Ausdruck. Eine Übersetzung mit HTML braucht `|safe`, aber **wende `|safe` nie auf einen `t()`-Aufruf an, dessen Platzhalter aus Benutzereingaben kommt**: Der Wert landet dann unescapt im HTML.

## Inertia

Teile die Sprache und die Übersetzungen, die eine Seite braucht, mit jeder Inertia-Seite aus deiner Middleware `HandleInertiaRequests`, die innerhalb der Sprach-Middleware läuft:

```rust
use laravel::inertia::{self, Props};

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(laravel_rust_localization::inertia::shared(&["messages", "nav"]))
    }
}
```

Die Props sind `locale`, `fallbackLocale`, `dir`, `locales`, `localeSwitcher` (ob es mehr als eine Sprache zur Wahl gibt) und `translations`. Nenne die Gruppen, die du brauchst, statt jeder Seite jede Übersetzung zu schicken.

### Übersetzungen einmal

Die Übersetzungen sind das meiste, was ein Seitenwechsel schickt. Deshalb schickt ein Seitenwechsel sie standardmäßig,
mit `translations_once`, nur, wenn der Client sie noch nicht hat: beim ersten Besuch, in einer anderen Sprache oder
nachdem sich die Texte mit einem Deploy geändert haben. Der Client hält sie unter einem Schlüssel wie
`translations.de.<version>`, die Version ein Hash der Texte, und die Seite liest `translations` wie bisher. Ein
teilweises Neuladen bringt sie nur, wenn es nach `translations` fragt.

Lass dein Sprachmenü nach dem Wechsel der Sprache den Prefetch-Cache von Inertia leeren:

```tsx
<Form action={updateLocale()} onSuccess={() => router.flushAll()}>
```

Ohne das Leeren kommt eine Seite, die vor dem Wechsel vorgeladen wurde, aus dem Cache in der alten Sprache, und sie kann
ganz ohne Texte kommen: Wird der Prefetch erst nach dem Wechsel beantwortet, hat die Seite die Texte der alten Sprache
nicht mehr zum Einsetzen. Ein Sprachmenü, das nicht leeren kann, schaltet die Einstellung aus, und jeder Besuch trägt
wieder die Übersetzungen:

```rust
Application::configure()
    .with_localization_config(|localization| localization.translations_once = false)
```

### Pluralformen im Browser

Die exportierten Übersetzungen behalten eine Pluralnachricht als Ganzes, als `{"one": ":count Rolle", "other": ":count Rollen"}`. Kommt sie aus einer Fallback-Sprache, nennt sie diese unter `@locale`, damit nach deren Regeln gewählt wird. [`js/choose.ts`](https://github.com/bastianhenneberg/laravel-rust-localization/blob/main/js/choose.ts) wählt ihren Text mit `Intl.PluralRules` des Browsers, das dieselben Formen benennt; kopiere die Datei neben die Funktion, die deine Platzhalter füllt:

```ts
import { choose, type Message, written } from '@/lib/choose';

const message = translations.app.roles as Message;
const text = choose(message, roles.length, locale).replaceAll(':count', written(roles.length, message, locale));
```

`written` schreibt die Zahl wie der Server, in der Sprache der Nachricht; die Tests prüfen beide gegen dieselben Zahlen.

Die Tests des Pakets prüfen Browser und Server gegen dieselbe Liste von Zahlen in Englisch, Deutsch, Französisch, Polnisch, Russisch, Arabisch und Japanisch. Ein Test, der die Schlüssel zweier Sprachen vergleicht, muss eine Pluralnachricht als einen Schlüssel behandeln: Deutsch und Polnisch geben verschiedene Formen derselben Nachricht an. `Locale::plural_forms` sagt, welche Formen eine Sprache braucht.

## Ohne Inertia

Schalte das Feature `inertia` ab. `trans`, der `Translator` und die `MiniJinja`-Funktionen arbeiten genauso, und `Translator::export` gibt alle Übersetzungen einer Sprache als verschachteltes JSON-Objekt für einen eigenen Client aus.

## Konfiguration

`with_localization()` liest die Umgebung. Für alles andere nimm stattdessen `with_localization_config`:

```rust
use laravel_rust_localization::{LocalizationExt, Source};

Application::configure()
    .with_localization_config(|localization| {
        localization.sources = vec![Source::Cookie, Source::AcceptLanguage]; // kein ?lang=
    })
```

| Feld | Variable | Standard | Beschreibung |
| --- | --- | --- | --- |
| `default_locale` | `APP_LOCALE` | `en` | Gilt, wenn eine Anfrage keine unterstützte Sprache nennt. |
| `fallback_locale` | `APP_FALLBACK_LOCALE` | `en` | Kommt zuletzt dran, wenn ein Schlüssel fehlt. |
| `supported` | `APP_LOCALES` (`en,de,pt-BR`) | Sprachen mit Dateien | Schränkt die Sprachen ein, bevorzugte zuerst. Jede braucht Dateien, und die Standardsprache muss dabei sein. |
| `lang_path` | `LANG_PATH` | `lang` | Das Übersetzungsverzeichnis, relativ zum Projekt. |
| `sources` | keine | Query, Cookie, Header | Wo die Sprache einer Anfrage gesucht wird, der Reihe nach. |
| `query_parameter` | keine | `lang` | Der Query-Parameter, der eine Sprache nennt. |
| `cookie` | keine | `locale` | Das Cookie, das die mit `remember_locale` gewählte Sprache hält. |
| `bundled_validation` | keine | `true` | Lädt die mitgelieferten Validierungsmeldungen. |
| `translate_validation` | keine | `true` | Übersetzt die Validierungsmeldungen des Frameworks. |
| `translations_once` | keine | `true` | Schickt Inertia-Seiten die [Übersetzungen einmal](#übersetzungen-einmal) je Sprache und Version der Texte. |
| `sets` | keine | keiner | Die [Textsätze](#textsätze), die dazu geladen werden; einen fügt `include` hinzu. |

Ein Wert in der Umgebung, der keine Sprache ist, etwa `APP_LOCALE=nope!`, oder eine Übersetzungsdatei, die sich nicht lesen lässt, **hält die Anwendung beim Start an** und nennt das Problem, statt erst bei der ersten Anfrage zu scheitern.

## Fehler

Übersetzen scheitert nie: Ein fehlender Schlüssel liefert den Schlüssel. Fehler kommen von den Rändern, als `LocalizationError`, das `std::error::Error` implementiert:

| Variante | Wann |
| --- | --- |
| `InvalidLocale` | Text, der keine Sprache wie `en` oder `pt-BR` ist |
| `Io` | eine Übersetzungsdatei oder ein Verzeichnis lässt sich nicht lesen |
| `InvalidFile` | eine Übersetzungsdatei ist kein gültiges JSON, zu groß, oder hat einen Wert, der weder Text noch eine Gruppe von Texten ist |

## Grenzen

- **Keine Datums- oder Währungsformate.** Nur `:count` wird geschrieben, wie die Sprache Zahlen schreibt; andere Platzhalter nehmen, was sie bekommen. Pluralnachrichten sind Grundzahlen („3 Rollen“); Ordnungszahlen („3.“) und Bereiche („1–3 Rollen“) werden nicht unterstützt.
- **Keine übersetzten Routen.** Die Sprache kommt aus Query, Cookie oder Browser, nie aus dem URL-Pfad.
- **Die Übersetzung der Validierung hängt am Wortlaut des Frameworks.** Sie erkennt die englischen Meldungen von `laravel-rust` 0.3. Ein neueres Framework, das eine Meldung umformuliert, braucht hier ein passendes Update. Die Tests des Pakets lassen das Framework jede Meldung schreiben, die es kann, und schlagen fehl, wenn eine nicht erkannt wird; eine Umformulierung fällt also vor einem Release auf, nicht in deiner Anwendung. Nur die Regeln, die eine Datenbank, einen angemeldeten Benutzer oder eine hochgeladene Datei brauchen (`unique`, `current_password`, `file`, `image`, `mimes`, `extensions`, `min_kilobytes`, `max_kilobytes`), werden allein über ihren Wortlaut verglichen.

## Entwickeln

```sh
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo test --no-default-features --locked   # der Kern allein
cargo deny check
scripts/rust-like-ci.sh                      # die Rust-Jobs der CI mit deren Rust, in Docker
```

Die Tests brauchen keine Datenbank, keine `.env` und keinen Server.

## Lizenz

MIT. Siehe `LICENSE`.
