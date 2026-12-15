# The README's examples, compiled

The README shows each example as you would write it. Here each one, under the README's section it stands in, has
what it needs around it to compile, in lines starting with `#` that rustdoc hides: `cargo test --doc --all-features`
compiles them, and `tests/readme.rs` checks that both READMEs show the same code as these, the German one with its
comments translated.

## Example 1 – Laravel Rust Localization

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"en".parse().unwrap(), None, r#"{"greeting": "Hello, :name!"}"#).unwrap();
catalog.add_json(&"de".parse().unwrap(), None, r#"{"greeting": "Hallo, :name!"}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();

let german: Locale = "de-AT".parse().unwrap();
assert_eq!(translator.translate(&german, "greeting", [("name", "Ada")]), "Hallo, Ada!"); // de-AT falls back to de
```

## Example 2 – 2. Register the provider

```rust,no_run
# use laravel_rust_localization::LocalizationExt;
# fn main() {
use laravel::Application;
use laravel_rust_localization::LocalizationExt;

Application::configure()
    .with_localization()
    // ...
# ;
# }
```

## Example 3 – 4. Connect users

```rust,no_run
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
# use laravel::prelude::*;
# use laravel::auth::Auth;
# use laravel::http::{Next, middleware};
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
# fn main() {}
```

## Example 4 – 4. Connect users

```rust,no_run
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
# use laravel::mail::{self, Mailable, Message};
# struct ResetPassword {
#     url: String,
# }
# impl Mailable for ResetPassword {
#     fn build(&self) -> laravel::Result<Message> {
#         Ok(Message::new().subject(self.url.clone()))
#     }
# }
# async fn send(user: User, url: String) -> laravel::Result<()> {
use laravel_rust_localization::{Locale, PrefersLocale, in_locale_of};

impl PrefersLocale for User {
    fn preferred_locale(&self) -> Option<Locale> {
        self.locale.as_deref()?.parse().ok()
    }
}

in_locale_of(&user, mail::to(&user.email).send(ResetPassword { url })).await?;
# Ok(())
# }
# fn main() {}
```

## Example 5 – Text sets

```rust,no_run
# use laravel::Application;
# use laravel_rust_localization::LocalizationExt;
# fn main() {
Application::configure()
    .with_localization_config(|localization| {
        #[cfg(feature = "notes")]
        localization.include("notes");
    })
# ;
# }
```

## Example 6 – Missing keys

```rust
use laravel_rust_localization::Translator;

let translator = Translator::builder()
    .on_missing(|locale, key| Some(format!("[{locale}] {key}")))
    .build();

assert_eq!(translator.translate(&"en".parse().unwrap(), "no.such.key", ()), "[en] no.such.key");
```

## Example 7 – Translating

```rust,no_run
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
# fn show(user: User) {
use laravel_rust_localization::{trans, trans_with};

let title = trans("messages.welcome");
let greeting = trans_with("messages.greeting", [("name", user.name.as_str())]);
# }
# fn main() {}
```

## Example 8 – Translating

```rust
use laravel_rust_localization::{Catalog, Locale, Translator};

let mut catalog = Catalog::new();
catalog.add_json(&"en".parse().unwrap(), Some("mail"), r#"{"subject": "Your receipt, :name"}"#).unwrap();
catalog.add_json(&"de".parse().unwrap(), Some("mail"), r#"{"subject": "Ihre Quittung, :name"}"#).unwrap();
let translator = Translator::builder().catalog(catalog).build();

let customer_locale: Locale = "de-CH".parse().unwrap();
assert_eq!(translator.translate(&customer_locale, "mail.subject", [("name", "Ada")]), "Ihre Quittung, Ada");
```

## Example 9 – Choosing by a number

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

## Example 10 – Keeping a visitor's choice

```rust,no_run
# use laravel::prelude::*;
# #[laravel::input]
# #[validate(anyone)]
# struct ChosenLanguage {
#     #[validate(required)]
#     locale: String,
# }
use laravel_rust_localization::{Locale, remember_locale};

async fn update(Valid(chosen): Valid<ChosenLanguage>) -> laravel::Result<Redirect> {
    if let Ok(locale) = Locale::parse(&chosen.locale) {
        remember_locale(&locale);
    }

    Ok(Redirect::back())
}
# fn main() {}
```

## Example 11 – Matching `Accept-Language`

```rust
use laravel_rust_localization::{Locale, negotiate};

let supported: Vec<Locale> = ["en", "de", "zh-Hans", "zh-Hant"].iter().map(|tag| tag.parse().unwrap()).collect();
let pick = |header| negotiate(header, &supported).map(|locale| locale.tag());

assert_eq!(pick("de-AT,de;q=0.9,en;q=0.8").as_deref(), Some("de"));
assert_eq!(pick("zh-TW").as_deref(), Some("zh-Hant")); // Traditional, never Simplified
assert_eq!(pick("fr,ja").as_deref(), None);
```

## Example 12 – The request scope, and spawned tasks

```rust,no_run
# async fn send_receipt() {}
# fn main() {
use laravel_rust_localization::Scope;

let scope = Scope::current();
laravel::task::spawn(async move {
    let work = async { send_receipt().await };
    match scope {
        Some(scope) => scope.run(work).await,
        None => work.await,
    }
});
# }
```

## Example 13 – Your own rules

```rust,no_run
# use laravel::Application;
# use laravel_rust_localization::LocalizationExt;
# fn main() {
Application::configure()
    .with_localization_config(|localization| {
        localization.add_validation_template("no_spaces", "The :attribute field must not contain spaces.");
    })
# ;
# }
```

## Example 14 – Inertia

```rust,no_run
# use laravel::prelude::*;
# struct HandleInertiaRequests;
use laravel::inertia::{self, Props};

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(laravel_rust_localization::inertia::shared(&["messages", "nav"]))
    }
}
# fn main() {}
```

## Example 15 – Translations once

```rust,no_run
# use laravel::Application;
# use laravel_rust_localization::LocalizationExt;
# fn main() {
Application::configure()
    .with_localization_config(|localization| localization.translations_once = false)
# ;
# }
```

## Example 16 – Configuration

```rust,no_run
# use laravel::Application;
# fn main() {
use laravel_rust_localization::{LocalizationExt, Source};

Application::configure()
    .with_localization_config(|localization| {
        localization.sources = vec![Source::Cookie, Source::AcceptLanguage]; // no ?lang=
    })
# ;
# }
```
