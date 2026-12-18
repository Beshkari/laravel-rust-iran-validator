use laravel::{
    Application, config::Env, http::StatusCode, testing::MakesHttpRequests, validation::Valid,
};
use laravel_rust_iran_validator::{
    IranMobile, IranNationalId,
    integration::{IranMobileRule, IranNationalIdRule, IranValidatorServiceProvider},
};
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
struct RegisterRequest {
    #[validate(required, IranNationalIdRule)]
    national_id: String,
    #[validate(required, IranMobileRule)]
    mobile: String,
}

async fn register(Valid(input): Valid<RegisterRequest>) -> Result<StatusCode, StatusCode> {
    let _national_id: IranNationalId = input
        .national_id
        .parse()
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let _mobile: IranMobile = input
        .mobile
        .parse()
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(StatusCode::NO_CONTENT)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(
            [("IRAN_VALIDATOR_LOCALE", "fa")]
                .into_iter()
                .collect::<Env>(),
        )
        .with_providers(|providers| {
            providers.add(IranValidatorServiceProvider);
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["national_id", "mobile"]);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/register", register);
            });
        })
        .create();

    app.boot().await?;
    app.post("/api/register")
        .json(json!({"national_id": "۰۱۲۳۴۵۶۷۸۹", "mobile": "۰۹۱۲۰۰۰۱۲۳۴"}))
        .await
        .assert_status(204);
    app.post("/api/register")
        .json(json!({"national_id": "۰۱۲۳۴۵۶۷۸۸", "mobile": "۰۹۱۲۰۰۰۱۲۳۴"}))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.national_id.0", "کد ملی معتبر وارد کنید.");
    Ok(())
}
