use laravel_rust_iran_validator::{
    InputFormat, IranCardNumber, IranEconomicCode, IranIban, IranLandline, IranLegalEntityId,
    IranMobile, IranNationalId, IranPassportNumber, IranPostalCode, MAX_INPUT_BYTES,
    NumeralSystems, ReferencePolicy, ValidationErrorKind, ValidationPolicy,
    registry::{BankRegistry, OperatorRegistry},
};
use proptest::prelude::*;

#[test]
fn raw_input_cap_applies_before_unicode_whitespace_is_trimmed() {
    let padding = " ".repeat(MAX_INPUT_BYTES - 10);
    let at_limit = format!("{padding}0123456789");
    assert_eq!(at_limit.len(), MAX_INPUT_BYTES);
    assert!(IranNationalId::is_valid(&at_limit));

    let beyond_limit = format!(" {at_limit}");
    assert_eq!(
        IranNationalId::validate(&beyond_limit).unwrap_err().kind(),
        ValidationErrorKind::InvalidLength
    );
    for spaces in [" ".repeat(1 << 20), "\u{2003}".repeat(1 << 18)] {
        let padded = format!("{spaces}+989120001234");
        let error = IranMobile::validate(&padded).unwrap_err();
        assert_eq!(error.kind(), ValidationErrorKind::InvalidLength);
        assert!(!format!("{error} {error:?}").contains("989120001234"));
        assert!(OperatorRegistry.by_number(&padded).is_none());
        assert!(BankRegistry.by_iban_code(&format!("{spaces}017")).is_none());
    }
}

#[test]
fn registry_and_validator_instances_are_thread_safe() {
    fn assert_send_and_sync<T: Send + Sync>() {}

    assert_send_and_sync::<ValidationPolicy>();
    assert_send_and_sync::<IranCardNumber>();
    assert_send_and_sync::<IranIban>();
    assert_send_and_sync::<BankRegistry>();
    assert_send_and_sync::<OperatorRegistry>();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                assert!(IranCardNumber::is_valid("6037990000000006"));
                assert_eq!(BankRegistry.by_iin("603799").unwrap().id, "melli");
                assert!(IranMobile::is_valid("+989120001234"));
                assert_eq!(
                    OperatorRegistry
                        .by_number("+989120001234")
                        .unwrap()
                        .original_operator()
                        .unwrap()
                        .id,
                    "mci"
                );
            });
        }
    });
}

proptest! {
    #[test]
    fn arbitrary_unicode_is_bounded_and_successful_normalization_is_idempotent(
        chars in prop::collection::vec(any::<char>(), 0..512),
        mode in any::<bool>(),
    ) {
        let input: String = chars.into_iter().collect();
        let policy = if mode {
            ValidationPolicy {
                input_format: InputFormat::Strict,
                numerals: NumeralSystems::ASCII.union(NumeralSystems::PERSIAN),
                reference_data: ReferencePolicy::RequireKnown,
            }
        } else {
            ValidationPolicy::default()
        };
        macro_rules! check {
            ($validator:ty) => {{
                let result = <$validator>::normalize_with(&input, policy);
                if input.len() > MAX_INPUT_BYTES {
                    prop_assert_eq!(
                        result.as_ref().unwrap_err().kind(),
                        ValidationErrorKind::InvalidLength,
                    );
                }
                if let Ok(value) = result {
                    prop_assert!(value.is_ascii());
                    let repeated = <$validator>::normalize(&value);
                    prop_assert_eq!(repeated.as_deref(), Ok(value.as_str()));
                }
            }};
        }
        check!(IranNationalId);
        check!(IranMobile);
        check!(IranCardNumber);
        check!(IranIban);
        check!(IranPostalCode);
        check!(IranLegalEntityId);
        check!(IranEconomicCode);
        check!(IranLandline);
        check!(IranPassportNumber);
    }

    #[test]
    fn luhn_detects_any_single_digit_change(
        serial in 0_u32..1_000_000_000,
        position in 0_usize..16,
        mutation in 1_u8..10,
    ) {
        let front = format!("603799{serial:09}");
        let sum: u16 = front.bytes().enumerate().map(|(index, digit)| {
            let digit = u16::from(digit - b'0');
            if index % 2 == 0 { [0, 2, 4, 6, 8, 1, 3, 5, 7, 9][digit as usize] } else { digit }
        }).sum();
        let check = (10 - sum % 10) % 10;
        let valid = format!("{front}{check}");
        prop_assert!(IranCardNumber::is_valid(&valid));
        let replacement = (valid.as_bytes()[position] - b'0' + mutation) % 10;
        let changed = format!("{}{replacement}{}", &valid[..position], &valid[position + 1..]);
        prop_assert_eq!(
            IranCardNumber::validate(&changed).unwrap_err().kind(),
            ValidationErrorKind::InvalidChecksum,
        );
    }
}
