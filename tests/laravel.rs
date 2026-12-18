use laravel::{
    Application, config::Env, http::StatusCode, testing::MakesHttpRequests, validation::Valid,
};
use laravel_rust_iran_validator::{
    EconomicCodeKind, IranCardNumber, IranEconomicCode, IranIban, IranLandline, IranLegalEntityId,
    IranMobile, IranNationalId, IranPassportNumber, IranPostalCode, Locale,
    integration::{
        IranCardNumberRule, IranEconomicCodeRule, IranIbanRule, IranLandlineRule,
        IranLegalEntityIdRule, IranMobileRule, IranNationalIdRule, IranPassportNumberRule,
        IranPostalCodeRule, IranValidatorConfig, IranValidatorServiceProvider,
    },
};
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
struct RegisterRequest {
    #[validate(required, IranNationalIdRule)]
    national_id: String,
    #[validate(required, IranMobileRule)]
    mobile: String,
    #[validate(required, IranCardNumberRule)]
    card: String,
    #[validate(required, IranIbanRule)]
    iban: String,
    #[validate(required, IranPostalCodeRule)]
    postal_code: String,
}

async fn register(Valid(input): Valid<RegisterRequest>) -> StatusCode {
    assert_eq!(input.national_id, "۰۱۲-۳۴۵۶۷۸-۹");
    assert_eq!(
        IranNationalId::normalize(&input.national_id).unwrap(),
        "0123456789"
    );
    assert_eq!(
        IranMobile::normalize(&input.mobile).unwrap(),
        "+989120001234"
    );
    assert_eq!(
        IranCardNumber::normalize(&input.card).unwrap(),
        "0000123456789015"
    );
    assert_eq!(
        IranIban::normalize(&input.iban).unwrap(),
        "IR560000123456789012345678"
    );
    assert_eq!(
        IranPostalCode::normalize(&input.postal_code).unwrap(),
        "0123456789"
    );
    StatusCode::NO_CONTENT
}

fn app(locale: Option<&str>) -> Application {
    let localized = locale.is_some();
    let env: Env = locale
        .map(|locale| ("IRAN_VALIDATOR_LOCALE", locale))
        .into_iter()
        .collect();
    Application::configure()
        .replace_env(env)
        .with_providers(move |providers| {
            if localized {
                providers.add(IranValidatorServiceProvider);
            }
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/register", register);
                route.post("/business", business);
            });
        })
        .create()
}

fn valid_body() -> Value {
    json!({
        "national_id": "۰۱۲-۳۴۵۶۷۸-۹",
        "mobile": "۰۹۱۲-۰۰۰-۱۲۳۴",
        "card": "0000 1234 5678 9015",
        "iban": "ir56 0000 1234 5678 9012 3456 78",
        "postal_code": "۰۱۲۳۴-56789"
    })
}

#[tokio::test]
async fn all_five_declarative_rules_accept_valid_input_without_provider() {
    let app = app(None);
    app.post("/api/register")
        .json(valid_body())
        .await
        .assert_status(204);
}

#[tokio::test]
async fn invalid_identifiers_return_localized_422_without_submitted_values() {
    let app = app(Some("fa-IR"));
    app.boot().await.unwrap();
    assert_eq!(
        app.config().section::<IranValidatorConfig>().locale,
        Locale::Persian
    );
    let cases = [
        ("national_id", "0123456788", "کد ملی معتبر وارد کنید."),
        (
            "mobile",
            "09420012345",
            "شمارهٔ همراه ایران معتبر وارد کنید.",
        ),
        (
            "card",
            "0000123456789014",
            "شمارهٔ کارت بانکی معتبر وارد کنید.",
        ),
        (
            "iban",
            "IR570000123456789012345678",
            "شمارهٔ شبا معتبر وارد کنید.",
        ),
        (
            "postal_code",
            "012345678SECRET",
            "کد پستی ایران معتبر وارد کنید.",
        ),
    ];
    let mut body = json!({});
    for (field, invalid, _) in cases {
        body[field] = json!(invalid);
    }

    let response = app.post("/api/register").json(body).await;
    response.assert_unprocessable();
    let result = response.json();
    let errors = result["errors"].as_object().unwrap();
    assert_eq!(errors.len(), cases.len());
    let serialized = result.to_string();
    for (field, invalid, message) in cases {
        assert_eq!(errors[field], json!([message]));
        assert!(!serialized.contains(invalid));
    }
}

#[tokio::test]
async fn english_defaults_and_required_or_non_string_values_return_422() {
    let app = app(None);
    let mut body = valid_body();
    body["national_id"] = json!("0123456788");
    body["card"] = json!(123456789015_u64);
    body["postal_code"] = json!(["private-postal-marker"]);
    body.as_object_mut().unwrap().remove("mobile");
    let response = app.post("/api/register").json(body).await;
    response
        .assert_unprocessable()
        .assert_json_path("errors.national_id.0", "Enter a valid Iranian national ID.");
    let result = response.json();
    let errors = result["errors"].as_object().unwrap();
    for field in ["national_id", "card", "postal_code", "mobile"] {
        assert!(errors.contains_key(field));
    }
    let serialized = result.to_string();
    for input in ["0123456788", "123456789015", "private-postal-marker"] {
        assert!(!serialized.contains(input));
    }
}

#[laravel::input]
#[validate(anyone)]
struct BusinessRequest {
    #[validate(required, IranLegalEntityIdRule)]
    legal_id: String,
    #[validate(required, IranEconomicCodeRule)]
    economic_code: String,
    #[validate(
        required,
        IranEconomicCodeRule::for_kind(EconomicCodeKind::CivilPartnership)
    )]
    partnership: String,
    #[validate(required, IranLandlineRule)]
    landline: String,
    #[validate(required, IranPassportNumberRule)]
    passport: String,
}

async fn business(Valid(input): Valid<BusinessRequest>) -> StatusCode {
    assert_eq!(
        IranLegalEntityId::normalize(&input.legal_id).unwrap(),
        "01234567893"
    );
    assert!(IranEconomicCode::is_valid(&input.economic_code));
    assert_eq!(
        IranEconomicCode::validate_as(&input.partnership, EconomicCodeKind::CivilPartnership)
            .unwrap()
            .as_str(),
        "01234567894"
    );
    assert_eq!(
        IranLandline::normalize(&input.landline).unwrap(),
        "+982122340000"
    );
    assert!(IranPassportNumber::is_valid(&input.passport));
    StatusCode::NO_CONTENT
}

fn business_body() -> Value {
    json!({
        "legal_id": "۰١2۳٤5۶7٨۹3",
        "economic_code": "۰١23456789۰0۰١",
        "partnership": "01234567894",
        "landline": "۰۲۱-٢۳4-0000",
        "passport": "s۰٠۱۲۳٤۵6"
    })
}

#[tokio::test]
async fn advanced_rules_accept_unicode_current_and_legacy_inputs() {
    let app = app(None);
    app.post("/api/business")
        .json(business_body())
        .await
        .assert_status(204);
    let mut legacy = business_body();
    legacy["economic_code"] = json!("٤۱۱000123456");
    legacy["passport"] = json!("d۰٠١٢٣۴۵");
    app.post("/api/business")
        .json(legacy)
        .await
        .assert_status(204);
}

#[tokio::test]
async fn advanced_rules_return_persian_422_without_submitted_values() {
    let app = app(Some("fa"));
    let cases = [
        (
            "legal_id",
            "01234567894",
            "شناسهٔ ملی شخص حقوقی معتبر وارد کنید.",
        ),
        (
            "economic_code",
            "01234567880001",
            "شمارهٔ اقتصادی معتبر وارد کنید.",
        ),
        (
            "partnership",
            "411000123456",
            "شمارهٔ اقتصادی معتبر وارد کنید.",
        ),
        (
            "landline",
            "09123450000",
            "شمارهٔ تلفن ثابت ایران معتبر وارد کنید.",
        ),
        (
            "passport",
            "S0012private",
            "شمارهٔ گذرنامهٔ ایران معتبر وارد کنید.",
        ),
    ];
    let mut body = json!({});
    for (field, invalid, _) in cases {
        body[field] = json!(invalid);
    }
    let response = app.post("/api/business").json(body).await;
    response.assert_unprocessable();
    let result = response.json();
    let errors = result["errors"].as_object().unwrap();
    assert_eq!(errors.len(), cases.len());
    let serialized = result.to_string();
    for (field, invalid, message) in cases {
        assert_eq!(errors[field], json!([message]));
        assert!(!serialized.contains(invalid));
    }
}

#[tokio::test]
async fn advanced_rules_produce_english_messages_and_reject_non_string_payloads() {
    let app = app(None);
    let mut body = business_body();
    body["economic_code"] = json!(12345678900001_u64);
    body["passport"] = json!("C0012345");
    let response = app.post("/api/business").json(body).await;
    response.assert_unprocessable().assert_json_path(
        "errors.passport.0",
        "Enter a valid Iranian passport number.",
    );
    let result = response.json();
    assert!(result["errors"]["economic_code"].is_array());
    assert!(!result.to_string().contains("12345678900001"));
}
