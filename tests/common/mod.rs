use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel_rust_localization::LocalizationExt;

#[laravel::input]
#[validate(anyone)]
pub struct Contact {
    #[validate(required)]
    name: String,
    #[validate(required, email)]
    email: String,
}

async fn store(Valid(_): Valid<Contact>) -> laravel::Result<&'static str> {
    Ok("sent")
}

/// An application with localization in German and English, and a form that validates.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_LOCALES", "en,de"), ("LANG_PATH", "tests/fixtures/app-lang")])
        .with_localization()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/contact", async || "form");
                route.post("/contact", store);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

/// The same application without this package, to compare with what the framework does itself.
pub fn without_localization() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/contact", async || "form");
                route.post("/contact", store);
            });
        })
        .create()
}
