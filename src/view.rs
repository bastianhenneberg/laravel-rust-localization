//! Translation functions for `MiniJinja` views.

use laravel::view::minijinja::value::{Kwargs, Value};
use laravel::view::minijinja::{Environment, Error};

use crate::params::Params;
use crate::plural::Count;
use crate::scope::locale as current;

/// Adds `t`, `t_choice`, `locale`, and `dir`.
pub(crate) fn register(environment: &mut Environment<'static>) {
    environment.add_function("t", translate);
    environment.add_function("t_choice", translate_choice);
    environment.add_function("locale", || current().tag());
    environment.add_function("dir", || if current().is_rtl() { "rtl" } else { "ltr" });
}

/// The remaining keyword arguments as placeholder values.
fn params(kwargs: &Kwargs) -> Result<Params, Error> {
    let mut params = Params::new();
    for name in kwargs.args() {
        let value: Value = kwargs.get(name)?;
        match value.as_str() {
            Some(text) => params.insert(name, text),
            None => params.insert(name, &value),
        };
    }
    kwargs.assert_all_used()?;

    Ok(params)
}

/// `{{ t("messages.greeting", name="Ada") }}`
#[expect(
    clippy::needless_pass_by_value,
    reason = "MiniJinja hands keyword arguments over by value"
)]
fn translate(key: &str, kwargs: Kwargs) -> Result<String, Error> {
    let params = params(&kwargs)?;

    Ok(crate::trans_with(key, params))
}

/// `{{ t_choice("messages.roles", roles|length) }}`, with placeholders as for `t`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "MiniJinja hands keyword arguments over by value"
)]
fn translate_choice(key: &str, count: Value, kwargs: Kwargs) -> Result<String, Error> {
    let params = params(&kwargs)?;
    let count = if let Ok(whole) = i64::try_from(count.clone()) {
        Count::from(whole)
    } else if let Ok(whole) = u64::try_from(count.clone()) {
        Count::from(whole)
    } else if let Ok(number) = f64::try_from(count) {
        Count::from(number)
    } else {
        return Err(Error::new(
            laravel::view::minijinja::ErrorKind::InvalidOperation,
            "t_choice needs a number to choose by",
        ));
    };

    Ok(crate::trans_choice(key, count, params))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Catalog, Locale, Scope, Translator};

    async fn render(template: &str, locale: &str, context: serde_json::Value) -> Result<String, Error> {
        let mut catalog = Catalog::new();
        catalog
            .add_json(&Locale::parse("en").unwrap(), None, r#"{"hi": "Hello, :name!"}"#)
            .unwrap();
        catalog
            .add_json(&Locale::parse("fr").unwrap(), None, r#"{"hi": "Bonjour, :name !"}"#)
            .unwrap();
        let translator = Translator::builder().catalog(catalog).build();

        let mut environment = Environment::new();
        register(&mut environment);
        let template = template.to_owned();
        let scope = Scope::new(translator, Locale::parse(locale).unwrap());

        scope
            .run(async move { environment.render_str(&template, Value::from_serialize(&context)) })
            .await
    }

    #[tokio::test]
    async fn t_translates_with_placeholders() {
        assert_eq!(
            render(r#"{{ t("hi", name="Ada") }}"#, "en", json!({})).await.unwrap(),
            "Hello, Ada!"
        );
        assert_eq!(
            render(r#"{{ t("hi", name="Ada") }}"#, "fr", json!({})).await.unwrap(),
            "Bonjour, Ada !"
        );
        assert_eq!(
            render(r#"{{ t("hi", name=user) }}"#, "en", json!({"user": "Bo"}))
                .await
                .unwrap(),
            "Hello, Bo!"
        );
        assert_eq!(
            render(r#"{{ t("missing") }}"#, "en", json!({})).await.unwrap(),
            "missing"
        );
        assert_eq!(
            render(r#"{{ t("hi", name=3) }}"#, "en", json!({})).await.unwrap(),
            "Hello, 3!"
        );
    }

    #[tokio::test]
    async fn placeholder_values_are_escaped_in_html_views() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(&Locale::parse("en").unwrap(), None, r#"{"hi": "Hello, :name!"}"#)
            .unwrap();
        let translator = Translator::builder().catalog(catalog).build();
        let mut environment = Environment::new();
        environment.set_auto_escape_callback(|_| laravel::view::minijinja::AutoEscape::Html);
        register(&mut environment);

        let html =
            Scope::new(translator, Locale::parse("en").unwrap())
                .run(async move {
                    environment.render_str(r#"{{ t("hi", name=user) }}"#, json!({"user": "<script>x</script>"}))
                })
                .await
                .unwrap();

        assert_eq!(html, "Hello, &lt;script&gt;x&lt;&#x2f;script&gt;!");
    }

    #[tokio::test]
    async fn t_choice_chooses_by_the_number() {
        let mut catalog = Catalog::new();
        catalog
            .add_json(
                &Locale::parse("de").unwrap(),
                None,
                r#"{"roles": {"=0": "Keine Rollen", "one": ":count Rolle von :name", "other": ":count Rollen von :name"}}"#,
            )
            .unwrap();
        let translator = Translator::builder().catalog(catalog).build();
        let mut environment = Environment::new();
        register(&mut environment);
        let render = |template: &'static str, context: serde_json::Value| {
            let scope = Scope::new(translator.clone(), Locale::parse("de").unwrap());
            let environment = environment.clone();
            async move {
                scope
                    .run(async move { environment.render_str(template, context) })
                    .await
            }
        };

        assert_eq!(
            render(r#"{{ t_choice("roles", 0) }}"#, json!({})).await.unwrap(),
            "Keine Rollen"
        );
        assert_eq!(
            render(
                r#"{{ t_choice("roles", roles|length, name="Ada") }}"#,
                json!({"roles": ["a"]})
            )
            .await
            .unwrap(),
            "1 Rolle von Ada"
        );
        assert_eq!(
            render(r#"{{ t_choice("roles", 2.5, name="Bo") }}"#, json!({}))
                .await
                .unwrap(),
            "2,5 Rollen von Bo"
        );
        let error = render(r#"{{ t_choice("roles", "many") }}"#, json!({}))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("t_choice needs a number"), "{error}");
    }

    #[tokio::test]
    async fn locale_and_direction() {
        assert_eq!(render("{{ locale() }}", "pt_br", json!({})).await.unwrap(), "pt-BR");
        assert_eq!(render("{{ dir() }}", "ar", json!({})).await.unwrap(), "rtl");
        assert_eq!(render("{{ dir() }}", "en", json!({})).await.unwrap(), "ltr");
    }

    #[tokio::test]
    async fn outside_a_request_the_key_is_returned() {
        let mut environment = Environment::new();
        register(&mut environment);

        assert_eq!(environment.render_str(r#"{{ t("hi", name="x") }}"#, ()).unwrap(), "hi");
        assert_eq!(environment.render_str("{{ locale() }}", ()).unwrap(), "en");
    }
}
