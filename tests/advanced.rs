use laravel_rust_iran_validator::{
    EconomicCodeKind, Identifier, IranEconomicCode, IranLandline, IranLegalEntityId, IranMobile,
    IranPassportNumber, Locale, ValidationErrorKind as Kind,
};

#[test]
fn legal_entity_id_checks_weighted_modulo_and_preserves_leading_zero() {
    let standard: IranLegalEntityId = " ۰١2۳٤5۶7٨۹3 ".parse().unwrap();
    assert_eq!(standard.as_str(), "01234567893");
    // The tenth digit affects both the last weight and the offset on every term.
    for synthetic in ["01234567817", "01234567840", "01234567860"] {
        assert!(IranLegalEntityId::is_valid(synthetic));
    }

    for (input, reason) in [
        ("01234567894", Kind::InvalidChecksum),
        ("01234567861", Kind::InvalidChecksum),
        ("33333333333", Kind::Placeholder),
        ("00000000000", Kind::Placeholder),
        ("1234567893", Kind::InvalidLength),
        ("012345678930", Kind::InvalidLength),
        ("0123-4567893", Kind::InvalidSeparator),
        ("0123456789\u{200c}3", Kind::InvalidCharacter),
    ] {
        let error = IranLegalEntityId::validate(input).unwrap_err();
        assert_eq!(error.identifier(), Identifier::LegalEntityId);
        assert_eq!(error.kind(), reason);
    }
}

#[test]
fn economic_codes_cover_current_and_archival_formats() {
    for (input, expected, kind) in [
        (
            " ۰١234567893 ",
            "01234567893",
            EconomicCodeKind::LegalEntity,
        ),
        (
            "۰١23456789۰0۰١",
            "01234567890001",
            EconomicCodeKind::Individual,
        ),
        ("٤۱۱000123456", "411000123456", EconomicCodeKind::Legacy),
    ] {
        assert_eq!(IranEconomicCode::normalize(input).unwrap(), expected);
        assert_eq!(
            IranEconomicCode::validate_as(input, kind).unwrap().as_str(),
            expected
        );
    }

    for (input, reason) in [
        ("01234567894", Kind::InvalidChecksum),
        ("01234567880001", Kind::InvalidChecksum),
        ("01234567890000", Kind::Placeholder),
        ("000000000000", Kind::Placeholder),
        ("0123456789", Kind::InvalidLength),
        ("0123456789001", Kind::InvalidLength),
        ("0123456789-0001", Kind::InvalidSeparator),
        ("0123456789O001", Kind::InvalidCharacter),
    ] {
        let error = IranEconomicCode::validate(input).unwrap_err();
        assert_eq!(error.identifier(), Identifier::EconomicCode);
        assert_eq!(error.kind(), reason);
    }
}

#[test]
fn ambiguous_economic_code_lengths_require_explicit_category() {
    let partnership = "01234567894";
    let foreign = "00012345678901";
    assert!(!IranEconomicCode::is_valid(partnership));
    assert!(!IranEconomicCode::is_valid(foreign));
    assert_eq!(
        IranEconomicCode::validate_as(partnership, EconomicCodeKind::CivilPartnership)
            .unwrap()
            .as_str(),
        partnership
    );
    assert_eq!(
        IranEconomicCode::validate_as("۰۰۰١23456789۰١", EconomicCodeKind::ForeignNational)
            .unwrap()
            .as_str(),
        foreign
    );
    for (input, kind, reason) in [
        (
            "00000000000",
            EconomicCodeKind::CivilPartnership,
            Kind::Placeholder,
        ),
        (
            "00000000000001",
            EconomicCodeKind::ForeignNational,
            Kind::Placeholder,
        ),
        (
            "00012345678900",
            EconomicCodeKind::ForeignNational,
            Kind::Placeholder,
        ),
        (
            "411000123456",
            EconomicCodeKind::LegalEntity,
            Kind::InvalidLength,
        ),
    ] {
        assert_eq!(
            IranEconomicCode::validate_as(input, kind)
                .unwrap_err()
                .kind(),
            reason
        );
    }
}

#[test]
fn fixed_numbers_cover_current_dialing_forms_and_fixed_only_ranges() {
    for input in [
        " ۰۲۱-۲٢۳۴-0000 ",
        "+98 21 2234 0000",
        "۰۰٩٨ ٢١ ٢٢٣٤ ٠٠٠٠",
        "982122340000",
        "2122340000",
    ] {
        assert_eq!(IranLandline::normalize(input).unwrap(), "+982122340000");
    }
    for input in [
        "01134560000",
        "08734560000",
        "09400000000",
        "09422100000",
        "09444000000",
    ] {
        assert!(IranLandline::is_valid(input));
        assert!(!IranMobile::is_valid(input));
    }
    for invalid in [
        "09120001234",
        "09422200000",
        "09600012345",
        "02222340000",
        "22340000",
        "0212345",
        "+972122340000",
        "+9802122340000",
        "(021)22340000",
        "021- 22340000",
        "02122340000 ext 31",
    ] {
        assert!(!IranLandline::is_valid(invalid));
    }
}

#[test]
fn tehran_migration_is_limited_to_the_documented_legacy_ranges() {
    for input in [
        "021-2340000",
        "+98 21 234 0000",
        "0098212340000",
        "98212340000",
        "212340000",
    ] {
        let canonical = IranLandline::normalize(input).unwrap();
        assert_eq!(canonical, "+982122340000");
        assert_eq!(IranLandline::normalize(&canonical).unwrap(), canonical);
    }
    assert_eq!(
        IranLandline::normalize("021 834 0000").unwrap(),
        "+982188340000"
    );
    for input in ["021 134 0000", "021 934 0000", "026 234 0000"] {
        assert_eq!(
            IranLandline::validate(input).unwrap_err().kind(),
            Kind::InvalidLength
        );
    }
}

#[test]
fn passport_accepts_the_printed_current_number_and_legacy_d_series() {
    assert_eq!(
        IranPassportNumber::normalize(" s۰٠۱۲۳٤۵6 ").unwrap(),
        "S00123456"
    );
    assert_eq!(
        IranPassportNumber::normalize("d۰٠١٢٣۴۵").unwrap(),
        "D0012345"
    );
    assert!(IranPassportNumber::is_valid("A01234568"));
    for (input, reason) in [
        ("00123456", Kind::InvalidPrefix),
        ("S0012345", Kind::InvalidLength),
        ("D001234", Kind::InvalidLength),
        ("S001234567", Kind::InvalidLength),
        ("S-00123456", Kind::InvalidSeparator),
        ("S0012 3456", Kind::InvalidSeparator),
        ("S0012345<", Kind::InvalidCharacter),
        ("Ｓ00123456", Kind::InvalidCharacter),
        ("S0012345X", Kind::InvalidCharacter),
    ] {
        let error = IranPassportNumber::validate(input).unwrap_err();
        assert_eq!(error.identifier(), Identifier::PassportNumber);
        assert_eq!(error.kind(), reason);
    }
}

#[test]
fn new_errors_and_values_remain_redacted() {
    let error = IranPassportNumber::validate("S0012private").unwrap_err();
    assert_eq!(
        error.identifier().label(Locale::Persian),
        "شمارهٔ گذرنامهٔ ایران"
    );
    assert_eq!(
        error.message(Locale::English),
        "The value contains an unsupported character."
    );
    assert!(!format!("{error} {error:?}").contains("S0012"));
    let value = IranPassportNumber::validate("S00123456").unwrap();
    assert_eq!(format!("{value:?}"), "IranPassportNumber(<redacted>)");
}
