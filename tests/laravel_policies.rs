use laravel::{
    Application,
    config::{Env, session::Driver},
    container::Inject,
    crypt::{Cipher, Encrypter},
    http::middleware::TrimStrings,
    http::{Json, StatusCode},
    testing::MakesHttpRequests,
    validation::Valid,
};
use laravel_rust_iran_validator::{
    EconomicCodeKind, InputFormat, NumeralSystems, ReferencePolicy, ValidationPolicy,
    integration::{
        BankRegistry, IranCardNumberRule, IranEconomicCodeRule, IranIbanRule, IranMobileRule,
        IranValidatorServiceProvider, OperatorRegistry,
    },
};
use serde_json::{Value, json};

const FLEXIBLE_MOBILE: ValidationPolicy = ValidationPolicy {
    input_format: InputFormat::Flexible,
    numerals: NumeralSystems::ALL,
    reference_data: ReferencePolicy::RequireKnown,
};

#[laravel::input]
#[validate(anyone)]
struct LookupRequest {
    #[validate(required, IranCardNumberRule)]
    card: String,
    #[validate(required, IranIbanRule)]
    iban: String,
    #[validate(required, IranMobileRule::with_policy(FLEXIBLE_MOBILE))]
    mobile: String,
    #[validate(
        required,
        IranEconomicCodeRule::for_kind_with_policy(EconomicCodeKind::Legacy, FLEXIBLE_MOBILE)
    )]
    legacy_economic_code: String,
}

async fn lookup(
    banks: Inject<BankRegistry>,
    operators: Inject<OperatorRegistry>,
    Valid(input): Valid<LookupRequest>,
) -> Json<Value> {
    assert_eq!(input.legacy_economic_code, "٤۱۱000123456");
    Json(json!({
        "card_issuer": banks.by_card(&input.card).map(|bank| bank.id),
        "iban_institution": banks.by_iban(&input.iban).map(|bank| bank.id),
        "original_operator": operators.by_number(&input.mobile)
            .and_then(|allocation| allocation.original_operator())
            .map(|operator| operator.id)
    }))
}

fn app(locale: &str) -> Application {
    let env: Env = [
        ("IRAN_VALIDATOR_LOCALE", locale),
        ("IRAN_VALIDATOR_INPUT_FORMAT", "flexible"),
        ("IRAN_VALIDATOR_NUMERALS", "ascii"),
        ("IRAN_VALIDATOR_REFERENCE_DATA", "require-known"),
    ]
    .into_iter()
    .collect();
    Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(IranValidatorServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<ValidationPolicy>().input_format = InputFormat::Strict;
        })
        .with_middleware(|middleware, _| {
            middleware.replace(TrimStrings::except(["card"]));
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/lookup", lookup);
            });
        })
        .create()
}

fn good_body() -> Value {
    json!({
        "card": "6037990000000006",
        "iban": "IR380630000000000000000000",
        "mobile": "۰۹۱۲-۰۰۰-۱۲۳۴",
        "legacy_economic_code": "٤۱۱000123456",
    })
}

#[tokio::test]
async fn policies_and_injected_registries_work_through_a_validated_request() {
    let app = app("en");
    assert_eq!(
        app.config().section::<ValidationPolicy>(),
        &ValidationPolicy {
            input_format: InputFormat::Strict,
            numerals: NumeralSystems::ASCII,
            reference_data: ReferencePolicy::RequireKnown,
        }
    );
    app.post("/api/lookup")
        .json(good_body())
        .await
        .assert_ok()
        .assert_json_path("card_issuer", "melli")
        .assert_json_path("iban_institution", "ansar")
        .assert_json_path("original_operator", "mci");
}

#[tokio::test]
async fn policy_failures_use_persian_422_messages_without_disclosing_values() {
    let app = app("fa");
    let mut body = good_body();
    body["card"] = json!("۶۰۳۷۹۹۰۰۰۰۰۰۰۰۰۶");
    body["iban"] = json!("ir380630000000000000000000");
    body["mobile"] = json!("09983001234");
    let response = app.post("/api/lookup").json(body).await;
    response
        .assert_unprocessable()
        .assert_json_path("errors.card.0", "از رقم‌های مجاز استفاده کنید.")
        .assert_json_path("errors.iban.0", "مقدار را در قالب استاندارد وارد کنید.")
        .assert_json_path(
            "errors.mobile.0",
            "بانک یا اپراتور اولیه در داده‌های مرجع ثبت نشده است.",
        );
    let result = response.json().to_string();
    for submitted in [
        "۶۰۳۷۹۹۰۰۰۰۰۰۰۰۰۶",
        "ir380630000000000000000000",
        "09983001234",
    ] {
        assert!(!result.contains(submitted));
    }
}

#[tokio::test]
async fn strict_rule_can_detect_outer_spaces_when_middleware_preserves_them() {
    let app = app("en");
    let mut body = good_body();
    body["card"] = json!(" 6037990000000006");
    app.post("/api/lookup")
        .json(body)
        .await
        .assert_unprocessable()
        .assert_json_path("errors.card.0", "Use the canonical input format.");
}

#[test]
fn invalid_policy_environment_values_are_startup_errors() {
    let env: Env = [("IRAN_VALIDATOR_NUMERALS", "ascii,unsupported")]
        .into_iter()
        .collect();
    let result = Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(IranValidatorServiceProvider);
        })
        .try_create();
    assert!(result.is_err());
}

#[laravel::input]
#[validate(anyone)]
struct PrivacyForm {
    #[validate(required, IranCardNumberRule)]
    card: String,
    #[validate(required)]
    label: String,
}

async fn privacy_form(Valid(form): Valid<PrivacyForm>) -> StatusCode {
    let _ = (form.card, form.label);
    StatusCode::NO_CONTENT
}

#[tokio::test]
async fn configured_browser_redirect_keeps_card_out_of_flashed_input() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_config(|config, _| {
            config.app.key = Some(Encrypter::generate_key(Cipher::Aes256Cbc));
            config.session.driver = Driver::Memory;
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["card"]);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/privacy-form", privacy_form);
            });
        })
        .create();
    let card = "6037990000000007";
    let response = app
        .post("/privacy-form")
        .from("/privacy-form")
        .form([("card", card), ("label", "Synthetic form")])
        .await;
    response
        .assert_redirect_to("/privacy-form")
        .assert_invalid(&["card"])
        .assert_session_has_input("label", "Synthetic form")
        .assert_session_missing_input("card");
    assert!(!response.text().contains(card));
}
