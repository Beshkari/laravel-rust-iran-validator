#![no_main]
#![forbid(unsafe_code)]

use laravel_rust_iran_validator::{
    EconomicCodeKind, InputFormat, IranCardNumber, IranEconomicCode, IranIban, IranLandline,
    IranLegalEntityId, IranMobile, IranNationalId, IranPassportNumber, IranPostalCode,
    MAX_INPUT_BYTES, NumeralSystems, ReferencePolicy, ValidationErrorKind, ValidationPolicy,
    registry::{BankRegistry, OperatorRegistry},
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let input = String::from_utf8_lossy(bytes);
    let strict = ValidationPolicy {
        input_format: InputFormat::Strict,
        numerals: NumeralSystems::ASCII.union(NumeralSystems::PERSIAN),
        reference_data: ReferencePolicy::RequireKnown,
    };

    macro_rules! check {
        ($validator:ty, $policy:expr) => {{
            let policy = $policy;
            let result = <$validator>::validate_with(&input, policy);
            assert_eq!(result.is_ok(), <$validator>::is_valid_with(&input, policy));
            if input.len() > MAX_INPUT_BYTES {
                assert_eq!(
                    result.as_ref().unwrap_err().kind(),
                    ValidationErrorKind::InvalidLength
                );
            }
            if let Ok(value) = result {
                assert!(value.as_str().is_ascii());
                assert_eq!(
                    <$validator>::normalize(value.as_str()).as_deref(),
                    Ok(value.as_str())
                );
            }
        }};
    }

    for policy in [ValidationPolicy::default(), strict] {
        check!(IranNationalId, policy);
        check!(IranMobile, policy);
        check!(IranCardNumber, policy);
        check!(IranIban, policy);
        check!(IranPostalCode, policy);
        check!(IranLegalEntityId, policy);
        check!(IranEconomicCode, policy);
        check!(IranLandline, policy);
        check!(IranPassportNumber, policy);

        for kind in [
            EconomicCodeKind::CivilPartnership,
            EconomicCodeKind::ForeignNational,
            EconomicCodeKind::Individual,
            EconomicCodeKind::LegalEntity,
            EconomicCodeKind::Legacy,
        ] {
            if let Ok(value) = IranEconomicCode::validate_as_with(&input, kind, policy) {
                assert_eq!(
                    IranEconomicCode::validate_as(value.as_str(), kind),
                    Ok(value)
                );
            }
        }
    }

    let _ = BankRegistry.by_iin(&input);
    let _ = BankRegistry.by_card(&input);
    let _ = BankRegistry.by_iban_code(&input);
    let _ = BankRegistry.by_iban(&input);
    let _ = OperatorRegistry.by_prefix(&input);
    let _ = OperatorRegistry.by_number(&input);
});
