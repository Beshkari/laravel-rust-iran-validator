use laravel_rust_iran_validator::{IranMobile, IranNationalId, IranPostalCode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let id: IranNationalId = "۰۱۲-۳۴۵۶۷۸-۹".parse()?;
    let mobile = IranMobile::normalize("۰۰۹۸ ۹۱۲ ۰۰۰ ۱۲۳۴")?;
    assert_eq!(id.as_str(), "0123456789");
    assert_eq!(mobile, "+989120001234");
    assert!(IranPostalCode::is_valid("۰۱۲۳۴-۵۶۷۸۹"));
    Ok(())
}
