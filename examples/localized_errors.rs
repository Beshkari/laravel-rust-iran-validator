use laravel_rust_iran_validator::{IranIban, Locale, ValidationErrorKind};

fn main() {
    let error = IranIban::validate("IR570000123456789012345678").unwrap_err();
    assert_eq!(error.kind(), ValidationErrorKind::InvalidChecksum);
    println!("{}", error.message(Locale::English));
    println!("{}", error.message(Locale::Persian));
}
