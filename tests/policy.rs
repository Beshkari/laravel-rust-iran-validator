use laravel_rust_iran_validator::{
    EconomicCodeKind, InputFormat, IranCardNumber, IranEconomicCode, IranIban, IranLandline,
    IranMobile, IranNationalId, IranPassportNumber, IranPostalCode, NumeralSystems,
    ReferencePolicy, ValidationErrorKind as Kind, ValidationPolicy,
};

#[test]
fn strict_layout_can_still_normalize_allowed_unicode_digits() {
    let strict = ValidationPolicy {
        input_format: InputFormat::Strict,
        ..ValidationPolicy::default()
    };
    assert_eq!(
        IranMobile::normalize_with("+۹۸۹۱۲٠٠٠١٢٣۴", strict).unwrap(),
        "+989120001234"
    );
    assert_eq!(
        IranPassportNumber::normalize_with("S۰۰۱۲۳۴۵۶", strict).unwrap(),
        "S00123456"
    );
    assert_eq!(
        IranCardNumber::normalize_with("۶۰۳۷۹۹۰۰۰۰۰۰۰۰۰۶", strict).unwrap(),
        "6037990000000006"
    );
    for input in [
        "09120001234",
        "989120001234",
        "00989120001234",
        "+98 9120001234",
        " +989120001234",
    ] {
        assert_eq!(
            IranMobile::validate_with(input, strict).unwrap_err().kind(),
            Kind::NonCanonicalFormat
        );
        assert_eq!(IranMobile::normalize(input).unwrap(), "+989120001234");
    }
    assert_eq!(
        IranLandline::validate_with("+98212340000", strict)
            .unwrap_err()
            .kind(),
        Kind::NonCanonicalFormat
    );
    assert_eq!(
        IranLandline::normalize("+98212340000").unwrap(),
        "+982122340000"
    );
    assert_eq!(
        IranIban::validate_with("ir060170000000000000000000", strict)
            .unwrap_err()
            .kind(),
        Kind::NonCanonicalFormat
    );
    assert_eq!(
        IranPostalCode::validate_with("12345-67890", strict)
            .unwrap_err()
            .kind(),
        Kind::NonCanonicalFormat
    );
    assert_eq!(
        IranCardNumber::validate_with("6037 9900 0000 0006", strict)
            .unwrap_err()
            .kind(),
        Kind::NonCanonicalFormat
    );
}

#[test]
fn numeral_policy_enforces_each_script_in_mixed_input() {
    let policy = ValidationPolicy {
        numerals: NumeralSystems::ASCII.union(NumeralSystems::PERSIAN),
        ..ValidationPolicy::default()
    };
    assert_eq!(
        IranNationalId::normalize_with("۰۱۲345۶۷۸9", policy).unwrap(),
        "0123456789"
    );
    assert_eq!(
        IranNationalId::validate_with("۰۱۲345٦۷۸9", policy)
            .unwrap_err()
            .kind(),
        Kind::UnsupportedNumeralSystem
    );
    let arabic = ValidationPolicy {
        numerals: NumeralSystems::ARABIC_INDIC,
        ..policy
    };
    assert!(IranNationalId::is_valid_with("٠١٢٣٤٥٦٧٨٩", arabic));
    assert!(!IranNationalId::is_valid_with("0123456789", arabic));
    assert_eq!(
        IranEconomicCode::validate_as_with("٠١٢٣٤٥٦٧٨٩٠٠٠١", EconomicCodeKind::Individual, arabic)
            .unwrap()
            .as_str(),
        "01234567890001"
    );
    assert_eq!(
        IranNationalId::validate_with("０123456789", policy)
            .unwrap_err()
            .kind(),
        Kind::InvalidCharacter
    );
    assert_eq!(
        " ASCII, Persian ".parse::<NumeralSystems>(),
        Ok(policy.numerals)
    );
    assert!("ascii,".parse::<NumeralSystems>().is_err());
    assert_eq!("strict".parse(), Ok(InputFormat::Strict));
    assert_eq!("require-known".parse(), Ok(ReferencePolicy::RequireKnown));
    assert!("other".parse::<ReferencePolicy>().is_err());
}

#[test]
fn reference_policy_is_optional_and_runs_after_structural_checks() {
    let known = ValidationPolicy {
        reference_data: ReferencePolicy::RequireKnown,
        ..ValidationPolicy::default()
    };
    assert!(IranCardNumber::is_valid_with("6037990000000006", known));
    assert!(IranCardNumber::is_valid_with("6273810000000009", known));
    assert!(IranIban::is_valid_with("IR380630000000000000000000", known));
    assert!(IranMobile::is_valid_with("09340001234", known));
    assert!(IranPostalCode::is_valid_with("1234567890", known));
    assert!(IranCardNumber::is_valid("0000120000000006"));
    assert!(IranIban::is_valid("IR040990000000000000000000"));
    assert!(IranMobile::is_valid("09983001234"));
    assert_eq!(
        IranCardNumber::validate_with("0000120000000006", known)
            .unwrap_err()
            .kind(),
        Kind::UnknownReference
    );
    assert_eq!(
        IranIban::validate_with("IR040990000000000000000000", known)
            .unwrap_err()
            .kind(),
        Kind::UnknownReference
    );
    assert_eq!(
        IranMobile::validate_with("09983001234", known)
            .unwrap_err()
            .kind(),
        Kind::UnknownReference
    );
    assert_eq!(
        IranCardNumber::validate_with("0000120000000007", known)
            .unwrap_err()
            .kind(),
        Kind::InvalidChecksum
    );
    assert_eq!(
        IranIban::validate_with("IR050990000000000000000000", known)
            .unwrap_err()
            .kind(),
        Kind::InvalidChecksum
    );
    assert_eq!(
        IranMobile::validate_with("09060001234", known)
            .unwrap_err()
            .kind(),
        Kind::InvalidPrefix
    );
}
