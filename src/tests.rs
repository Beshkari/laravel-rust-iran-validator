use crate::{
    Identifier, IranCardNumber, IranIban, IranMobile, IranNationalId, IranPostalCode, Locale,
    ValidationErrorKind as Kind,
};
use proptest::prelude::*;

#[test]
fn national_id_checks_each_modulo_branch_and_preserves_leading_zeros() {
    for synthetic in ["0123456789", "0000000061", "0100000010"] {
        assert!(IranNationalId::is_valid(synthetic));
    }
    let value: IranNationalId = "\u{2003}۰۱۲-٣٤۵678-۹\t".parse().unwrap();
    assert_eq!(value.as_str(), "0123456789");
    for (input, reason) in [
        ("0123456788", Kind::InvalidChecksum),
        ("1111111111", Kind::Placeholder),
        ("0000000000", Kind::Placeholder),
        ("123456789", Kind::InvalidLength),
        ("01-23456789", Kind::InvalidSeparator),
        ("012--345678-9", Kind::InvalidSeparator),
        ("012-345678-9-", Kind::InvalidSeparator),
    ] {
        assert_eq!(IranNationalId::validate(input).unwrap_err().kind(), reason);
    }
}

#[test]
fn mobile_accepts_domestic_and_international_forms() {
    for within_iran in [
        "09120001234",
        "۹١٢۰۰۰1234",
        "98 912-000-1234",
        "۰۰٩٨ ۹۱۲ ۰۰۰ ۱۲۳۴",
        " +98 912-000-1234 ",
    ] {
        assert_eq!(IranMobile::normalize(within_iran).unwrap(), "+989120001234");
    }
    for mobile_range in ["0905", "0923", "093", "099510", "099832", "099934"] {
        let value = format!("{mobile_range:0<11}");
        assert!(IranMobile::is_valid(&value));
    }
    for invalid in [
        "02100012345",
        "09420012345",
        "09600012345",
        "09950012345",
        "09060012345",
        "09983512345",
        "+97 9120001234",
        "+9809120001234",
        "+ 989120001234",
        "0912- 0001234",
        "0912\t0001234",
        "0912(000)1234",
        "09120001234x5",
        "0912000123",
    ] {
        assert!(!IranMobile::is_valid(invalid));
    }
}

#[test]
fn card_number_checks_luhn_and_grouping() {
    let value = IranCardNumber::try_from(" ۰۰۰٠-١۲۳4 ۵۶۷۸-۹۰۱۵ ").unwrap();
    assert_eq!(value.into_string(), "0000123456789015");
    assert_eq!(
        IranCardNumber::validate("0000123456789014")
            .unwrap_err()
            .kind(),
        Kind::InvalidChecksum
    );
    assert_eq!(
        IranCardNumber::validate("0".repeat(16).as_str())
            .unwrap_err()
            .kind(),
        Kind::Placeholder
    );
    for invalid in [
        "0000-1234-5678-901",
        "0 000123456789015",
        "0000—1234-5678-9015",
        "0000  1234 5678 9015",
    ] {
        assert!(!IranCardNumber::is_valid(invalid));
    }
}

#[test]
fn iban_checks_country_check_digits_and_print_format() {
    assert_eq!(
        IranIban::normalize(" ir۵۶ ۰۰0٠ ١٢۳4 ۵۶۷۸ ۹۰۱۲ ٣٤۵6 ۷۸ ").unwrap(),
        "IR560000123456789012345678"
    );
    for good in [
        "IR020000000000000000000070",
        "IR970000000000000000000009",
        "IR980000000000000000000088",
    ] {
        assert!(IranIban::is_valid(good));
    }
    for (bad, reason) in [
        ("IR570000123456789012345678", Kind::InvalidChecksum),
        ("IR990000000000000000000070", Kind::InvalidChecksum),
        ("IR000000000000000000000009", Kind::InvalidChecksum),
        ("IR010000000000000000000088", Kind::InvalidChecksum),
        ("DE560000123456789012345678", Kind::InvalidPrefix),
        ("IR56A000123456789012345678", Kind::InvalidCharacter),
        ("IR56-0000123456789012345678", Kind::InvalidSeparator),
        ("I R560000123456789012345678", Kind::InvalidSeparator),
        ("IR56000012345678901234567", Kind::InvalidLength),
    ] {
        assert_eq!(IranIban::validate(bad).unwrap_err().kind(), reason);
    }
}

#[test]
fn postal_code_validates_the_ten_digit_shape() {
    for input in ["0123456789", "۰۱۲۳۴-٥٦٧٨٩", " 01234 56789 "] {
        assert_eq!(IranPostalCode::normalize(input).unwrap(), "0123456789");
    }
    for invalid in [
        "012345678",
        "01234567890",
        "0123-456789",
        "01234/56789",
        "01234\u{a0}56789",
    ] {
        assert!(!IranPostalCode::is_valid(invalid));
    }
}

#[test]
fn errors_and_debug_are_redacted() {
    let marker = "01234private-marker6789";
    let error = IranPostalCode::validate(marker).unwrap_err();
    assert_eq!(error.identifier(), Identifier::PostalCode);
    assert_eq!(error.kind(), Kind::InvalidCharacter);
    assert_eq!(
        error.message(Locale::Persian),
        "مقدار واردشده نویسهٔ نامعتبر دارد."
    );
    assert_eq!(
        error.message(Locale::English),
        "The value contains an unsupported character."
    );
    for rendering in [error.to_string(), format!("{error:?}")] {
        assert!(!rendering.contains("private-marker"));
        assert!(!rendering.contains("01234"));
    }
    let value = IranNationalId::validate("0123456789").unwrap();
    assert_eq!(format!("{value:?}"), "IranNationalId(<redacted>)");
}

#[test]
fn empty_and_unsupported_unicode_are_rejected() {
    assert_eq!(
        IranNationalId::validate(" \t\n").unwrap_err().kind(),
        Kind::Empty
    );
    for symbol in [
        "\u{200b}", "\u{200c}", "\u{200f}", "\u{202e}", "\u{feff}", "０", "⁰", "०", "\0",
    ] {
        let invalid = format!("01234{symbol}56789");
        assert_eq!(
            IranNationalId::validate(&invalid).unwrap_err().kind(),
            Kind::InvalidCharacter
        );
    }
    let oversized = "0".repeat(50_000);
    assert_eq!(
        IranIban::validate(&oversized).unwrap_err().kind(),
        Kind::InvalidLength
    );
    assert_eq!(" FA-ir ".parse(), Ok(Locale::Persian));
    assert_eq!("en".parse(), Ok(Locale::English));
    assert!("unknown".parse::<Locale>().is_err());
}

proptest! {
    #[test]
    fn postal_normalization_preserves_arbitrarily_mixed_digits(
        digits in prop::array::uniform10(0_u8..10),
        scripts in prop::array::uniform10(0_usize..3),
    ) {
        let zeros = ['0', '٠', '۰'];
        let input: String = digits.iter().zip(scripts)
            .map(|(&digit, script)| char::from_u32(u32::from(zeros[script]) + u32::from(digit)).unwrap())
            .collect();
        let expected: String = digits.into_iter().map(|digit| char::from(b'0' + digit)).collect();
        let normalized = IranPostalCode::normalize(&input).unwrap();
        prop_assert_eq!(&normalized, &expected);
        prop_assert_eq!(IranPostalCode::normalize(&normalized).unwrap(), expected);
    }

    #[test]
    fn iban_agrees_with_a_whole_number_modulo_oracle(
        bban in 0_u128..100_000_000_000_000_000_000_u128,
        mutation in 1_u8..10,
    ) {
        let bban = format!("{bban:022}");
        let expanded_with_zero_check: u128 = format!("{bban}182700").parse().unwrap();
        let check = 98 - expanded_with_zero_check % 97;
        let iban = format!("IR{check:02}{bban}");
        prop_assert!(IranIban::is_valid(&iban));

        let last = (iban.as_bytes()[25] - b'0' + mutation) % 10;
        let changed = format!("{}{last}", &iban[..25]);
        prop_assert!(!IranIban::is_valid(&changed));
    }
}
