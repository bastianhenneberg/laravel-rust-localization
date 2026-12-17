//! The bundled templates are the framework's English messages, word for word: the package recognizes a
//! message by its wording. A framework release that rewords one would leave it untranslated without a
//! word, so this test makes the framework produce every message it can and checks that each is
//! recognized.

#![recursion_limit = "512"]

use std::collections::{BTreeSet, HashMap};

use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use laravel_rust_localization::{Locale, Translator, ValidationTranslator};

/// Rules this test can't make fail: they need a database, a signed-in user, or an uploaded file.
const NOT_PRODUCED: &[&str] = &[
    "unique",
    "current_password",
    "file",
    "image",
    "mimes",
    "extensions",
    "min_kilobytes",
    "max_kilobytes",
];

/// One field per rule, named after the rule, with input that breaks it.
#[laravel::input]
#[validate(anyone)]
struct EveryRule {
    #[validate(min_value(10))]
    min_value: i64,
    #[validate(max_value(1))]
    max_value: i64,
    #[validate(decimal(2))]
    decimal: f64,
    #[validate(multiple_of(12))]
    multiple_of: i64,
    #[validate(gt(two))]
    gt: i64,
    #[validate(gte(two))]
    gte: i64,
    #[validate(lt(one))]
    lt: i64,
    #[validate(lte(one))]
    lte: i64,
    two: i64,
    one: i64,
    #[validate(date)]
    date: String,
    #[validate(timezone)]
    timezone: String,
    #[validate(date_format("%d/%m/%Y"))]
    date_format: String,
    #[validate(date_equals(day))]
    date_equals: String,
    #[validate(after(day))]
    after: String,
    #[validate(after_or_equal(day))]
    after_or_equal: String,
    #[validate(before(day))]
    before: String,
    #[validate(before_or_equal(day))]
    before_or_equal: String,
    day: String,
    #[validate(after_today)]
    after_today: String,
    #[validate(today_or_after)]
    today_or_after: String,
    #[validate(before_today)]
    before_today: String,
    #[validate(today_or_before)]
    today_or_before: String,
    #[validate(min_length(5))]
    min_length: String,
    #[validate(max_length(1))]
    max_length: String,
    max_bytes: laravel::hash::Password,
    #[validate(filled)]
    filled: Option<String>,
    #[validate(present)]
    present: Option<String>,
    #[validate(missing)]
    missing: Option<String>,
    #[validate(accepted)]
    accepted: String,
    #[validate(declined)]
    declined: String,
    #[validate(ascii)]
    ascii: String,
    #[validate(alpha)]
    alpha: String,
    #[validate(alpha_dash)]
    alpha_dash: String,
    #[validate(alpha_num)]
    alpha_num: String,
    #[validate(lowercase)]
    lowercase: String,
    #[validate(uppercase)]
    uppercase: String,
    #[validate(email)]
    email: String,
    #[validate(url)]
    url: String,
    #[validate(hex_color)]
    hex_color: String,
    #[validate(ip)]
    ip: String,
    #[validate(ipv4)]
    ipv4: String,
    #[validate(ipv6)]
    ipv6: String,
    #[validate(mac_address)]
    mac_address: String,
    #[validate(json)]
    json: String,
    #[validate(uuid)]
    uuid: String,
    #[validate(ulid)]
    ulid: String,
    #[validate(regex(r"\A[A-Z]+\z"))]
    regex: String,
    #[validate(base64)]
    base64: String,
    #[validate(digits(4))]
    digits: String,
    #[validate(min_digits(4))]
    min_digits: String,
    #[validate(max_digits(1))]
    max_digits: String,
    #[validate(digits_between(4, 6))]
    digits_between: String,
    kind: String,
    #[validate(accepted_if(kind, "ship"))]
    accepted_if: String,
    #[validate(declined_if(kind, "ship"))]
    declined_if: String,
    #[validate(present_if(kind, "ship"))]
    present_if: Option<String>,
    #[validate(present_unless(kind, "pickup"))]
    present_unless: Option<String>,
    #[validate(missing_if(kind, "ship"))]
    missing_if: Option<String>,
    #[validate(missing_unless(kind, "pickup"))]
    missing_unless: Option<String>,
    #[validate(required_if(kind, "ship"))]
    required_if: Option<String>,
    #[validate(required_unless(kind, "pickup"))]
    required_unless: Option<String>,
    #[validate(prohibited_if(kind, "ship"))]
    prohibited_if: Option<String>,
    #[validate(prohibited_unless(kind, "pickup"))]
    prohibited_unless: Option<String>,
    #[validate(required_with(kind))]
    required_with: Option<String>,
    #[validate(required_with_all(kind, day))]
    required_with_all: Option<String>,
    #[validate(required_without(absent))]
    required_without: Option<String>,
    #[validate(required_without_all(absent))]
    required_without_all: Option<String>,
    absent: Option<String>,
    #[validate(present_with(kind))]
    present_with: Option<String>,
    #[validate(present_with_all(kind, day))]
    present_with_all: Option<String>,
    #[validate(missing_with(kind))]
    missing_with: Option<String>,
    #[validate(missing_with_all(kind, day))]
    missing_with_all: Option<String>,
    #[validate(prohibits(kind))]
    prohibits: Option<String>,
    yes: String,
    no: String,
    #[validate(required_if_accepted(yes))]
    required_if_accepted: Option<String>,
    #[validate(required_if_declined(no))]
    required_if_declined: Option<String>,
    #[validate(prohibited_if_accepted(yes))]
    prohibited_if_accepted: Option<String>,
    #[validate(prohibited_if_declined(no))]
    prohibited_if_declined: Option<String>,
    #[validate(starts_with("+49"))]
    starts_with: String,
    #[validate(ends_with(".png"))]
    ends_with: String,
    #[validate(doesnt_start_with("_"))]
    doesnt_start_with: String,
    #[validate(doesnt_end_with(".exe"))]
    doesnt_end_with: String,
    #[validate(same(kind))]
    same: String,
    #[validate(different(kind))]
    different: String,
    #[validate(confirmed)]
    confirmed: String,
    confirmed_confirmation: String,
    #[validate(required)]
    required: Option<String>,
    string: String,
    integer: i64,
    numeric: f64,
    boolean: bool,
    character: char,
    array: Vec<String>,
    #[validate(min_items(2))]
    min_items: Vec<String>,
    #[validate(max_items(1))]
    max_items: Vec<String>,
    #[validate(distinct)]
    distinct: Vec<String>,
    #[validate(contains(["editor"]))]
    contains: Vec<String>,
    #[validate(doesnt_contain(["admin"]))]
    doesnt_contain: Vec<String>,
    #[validate(allowed_keys("name"))]
    allowed_keys: HashMap<String, String>,
    #[validate(required_keys("email"))]
    required_keys: HashMap<String, String>,
    finite: f32,
    #[validate(list)]
    list: serde_json::Value,
    #[validate(between(1, 5))]
    between: i64,
    #[validate(prohibited)]
    prohibited: Option<String>,
    invalid: laravel::str::Uuid,
    #[validate(password(min = 1, letters))]
    password_letters: String,
    #[validate(password(min = 1, mixed_case))]
    password_mixed_case: String,
    #[validate(password(min = 1, numbers))]
    password_numbers: String,
    #[validate(password(min = 1, symbols))]
    password_symbols: String,
}

async fn store(Valid(_): Valid<EveryRule>) -> &'static str {
    "valid"
}

/// `one_of`, with its list given in `rules`: the same in every spelling of the attribute the framework accepts. Apart
/// from `EveryRule`, because Laravel checks the rules from `rules` only when every field decoded.
#[laravel::input]
struct OneOf {
    one_of: String,
}

impl ValidatesRequest for OneOf {
    fn authorize(_request: &Request) -> impl Future<Output = laravel::Result<bool>> {
        std::future::ready(Ok(true))
    }

    fn rules(&self, _request: &Request, rules: Rules) -> impl Future<Output = laravel::Result<Rules>> {
        std::future::ready(Ok(rules.field("one_of", [Rule::one_of(["draft", "published"])])))
    }
}

async fn choose(Valid(_): Valid<OneOf>) -> &'static str {
    "valid"
}

fn breaking_input() -> serde_json::Value {
    json!({
        "min_value": 1, "max_value": 5, "decimal": 1.5, "multiple_of": 5,
        "gt": 1, "gte": 1, "lt": 2, "lte": 2, "two": 2, "one": 1,
        "date": "2024-02-30", "timezone": "Mars/Base", "date_format": "2024-01-01",
        "day": "2024-06-15", "date_equals": "2024-06-16", "after": "2024-06-14", "after_or_equal": "2024-06-14",
        "before": "2024-06-16", "before_or_equal": "2024-06-16",
        "after_today": "2000-01-01", "today_or_after": "2000-01-01",
        "before_today": "2999-01-01", "today_or_before": "2999-01-01",
        "min_length": "ab", "max_length": "ab", "max_bytes": "x".repeat(laravel::hash::MAX_PASSWORD_BYTES + 1),
        "filled": "", "missing": "here",
        "accepted": "no", "declined": "yes",
        "ascii": "ä", "alpha": "a1", "alpha_dash": "a b", "alpha_num": "a-b",
        "lowercase": "A", "uppercase": "a",
        "email": "nope", "url": "nope", "hex_color": "nope", "ip": "nope", "ipv4": "nope", "ipv6": "nope",
        "mac_address": "nope", "json": "{", "uuid": "nope", "ulid": "nope", "regex": "abc", "base64": "!!",
        "digits": "12", "min_digits": "12", "max_digits": "12", "digits_between": "12",
        "kind": "ship",
        "accepted_if": "no", "declined_if": "yes",
        "missing_if": "here", "missing_unless": "here", "prohibited_if": "here", "prohibited_unless": "here",
        "missing_with": "here", "missing_with_all": "here", "prohibits": "here",
        "yes": "yes", "no": "no", "prohibited_if_accepted": "here", "prohibited_if_declined": "here",
        "starts_with": "0", "ends_with": "a.jpg", "doesnt_start_with": "_a", "doesnt_end_with": "a.exe",
        "same": "pickup", "different": "ship",
        "confirmed": "a", "confirmed_confirmation": "b",
        "string": 5, "integer": "x", "numeric": "x", "boolean": "x", "character": "xy", "array": "x",
        "min_items": ["a"], "max_items": ["a", "b"], "distinct": ["a", "a"], "contains": ["a"],
        "doesnt_contain": ["admin"],
        "allowed_keys": {"other": "x"}, "required_keys": {"name": "x"},
        "between": 9, "finite": 1e300, "list": {"a": 1}, "prohibited": "here", "invalid": "nope",
        "password_letters": "1", "password_mixed_case": "a", "password_numbers": "a", "password_symbols": "a",
    })
}

#[laravel::test]
async fn every_message_the_framework_writes_is_recognized() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/every-rule", store);
                route.post("/one-of", choose);
            });
        })
        .create();

    let mut errors = serde_json::Map::new();
    for (path, input) in [
        ("/every-rule", breaking_input()),
        ("/one-of", json!({"one_of": "other"})),
    ] {
        let response = app.post(path).header("accept-language", "en").json(input).await;
        response.assert_status(422);
        let serde_json::Value::Object(found) = response.json()["errors"].clone() else {
            panic!("the errors by field");
        };
        errors.extend(found);
    }

    let validation = ValidationTranslator::new(Translator::builder().bundled().unwrap().build());
    let german = Locale::parse("de").unwrap();
    let unrecognized: Vec<String> = errors
        .iter()
        .flat_map(|(field, messages)| {
            messages
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|message| message.as_str())
                .filter(|message| validation.translate_message(field, message, &german).is_none())
                .map(move |message| format!("{field}: {message}"))
        })
        .collect();
    assert_eq!(unrecognized, Vec::<String>::new(), "messages the package doesn't know");

    let bundled: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(include_str!("../resources/lang/en/validation.json")).unwrap();
    let rules: BTreeSet<&str> = bundled
        .iter()
        .filter(|(_, template)| template.is_string())
        .map(|(rule, _)| rule.as_str())
        .filter(|rule| !NOT_PRODUCED.contains(rule))
        .collect();
    let produced: BTreeSet<&str> = errors.keys().map(String::as_str).collect();
    assert_eq!(
        rules.difference(&produced).collect::<Vec<_>>(),
        Vec::<&&str>::new(),
        "rules this test doesn't produce a message for"
    );
}
