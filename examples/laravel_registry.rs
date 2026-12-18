use laravel::{
    Application, config::Env, container::Inject, http::Json, testing::MakesHttpRequests,
    validation::Valid,
};
use laravel_rust_iran_validator::{
    Locale, ReferencePolicy, ValidationPolicy,
    integration::{
        BankRegistry, IranIbanRule, IranMobileRule, IranValidatorServiceProvider, OperatorRegistry,
    },
};
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
struct ReferenceRequest {
    #[validate(required, IranIbanRule)]
    iban: String,
    #[validate(required, IranMobileRule)]
    mobile: String,
}

async fn reference(
    banks: Inject<BankRegistry>,
    operators: Inject<OperatorRegistry>,
    Valid(input): Valid<ReferenceRequest>,
) -> Json<Value> {
    let bank = banks
        .by_iban(&input.iban)
        .map(|bank| bank.name(Locale::English));
    let original_operator = operators
        .by_number(&input.mobile)
        .and_then(|allocation| allocation.original_operator())
        .map(|operator| operator.name(Locale::English));
    Json(json!({ "bank": bank, "original_operator": original_operator }))
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(IranValidatorServiceProvider);
        })
        .with_config(|config, _| {
            config.set(ValidationPolicy {
                reference_data: ReferencePolicy::RequireKnown,
                ..ValidationPolicy::default()
            });
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["iban", "mobile"]);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/reference", reference);
            });
        })
        .create();

    app.post("/api/reference")
        .json(json!({"iban": "IR060170000000000000000000", "mobile": "۰۹۱۲۰۰۰۱۲۳۴"}))
        .await
        .assert_ok()
        .assert_json_path("bank", "Bank Melli Iran")
        .assert_json_path(
            "original_operator",
            "Mobile Communications Company of Iran (MCI)",
        );
}
