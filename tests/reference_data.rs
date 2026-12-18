use laravel_rust_iran_validator::{
    IranCardNumber, IranIban, IranMobile, Locale,
    registry::{BANK_DATASET, BankRegistry, BankStatus, MOBILE_DATASET, OperatorRegistry},
};
use std::collections::HashSet;

#[test]
fn bank_lookup_is_independent_of_checksums() {
    let melli = BankRegistry.by_iin("۶٠۳۷۹۹").unwrap();
    assert_eq!(melli.id, "melli");
    assert_eq!(melli.name(Locale::Persian), "بانک ملی ایران");
    assert_eq!(melli.name(Locale::English), "Bank Melli Iran");
    assert_eq!(melli.status, BankStatus::Active);
    assert_eq!(BankRegistry.by_iin("60379900"), Some(melli));
    assert_eq!(BankRegistry.by_iban_code("۰١7"), Some(melli));
    assert_eq!(BankRegistry.by_card("۶۰۳۷-۹۹۰۰-۰۰۰۰-۰۰۰۷"), Some(melli));
    assert_eq!(
        BankRegistry.by_iban("ir00 0170 0000 0000 0000 0000 00"),
        Some(melli)
    );
    assert!(!IranCardNumber::is_valid("6037990000000007"));
    assert!(!IranIban::is_valid("IR000170000000000000000000"));
    assert!(IranCardNumber::is_valid("0000120000000006"));
    assert!(IranIban::is_valid("IR040990000000000000000000"));
    assert!(BankRegistry.by_card("0000120000000006").is_none());
    assert!(BankRegistry.by_iban("IR040990000000000000000000").is_none());
    assert!(BankRegistry.by_iin("60379").is_none());
    assert!(BankRegistry.by_iin("603799!").is_none());
    assert!(BankRegistry.by_iban_code("17").is_none());
    assert!(BankRegistry.by_iban("DE060170000000000000000000").is_none());
}

#[test]
fn historical_bank_codes_preserve_issuer_and_record_takeover() {
    for (iin, code, id, successor) in [
        ("627381", "063", "ansar", "sepah"),
        ("636214", "062", "ayandeh", "melli"),
        ("507677", "080", "noor", "melli"),
    ] {
        let bank = BankRegistry.by_iin(iin).unwrap();
        assert_eq!(bank.id, id);
        assert_eq!(
            bank.status,
            BankStatus::Historical {
                successor: Some(successor)
            }
        );
        assert_eq!(BankRegistry.by_iban_code(code), Some(bank));
    }
    assert_eq!(
        BankRegistry.by_iban_code("051").unwrap().status,
        BankStatus::Historical { successor: None }
    );
}

#[test]
fn mobile_lookup_distinguishes_plan_coverage_and_original_assignments() {
    let mci = OperatorRegistry.by_number("+98 ۹۱۲ ۰۰٠ ١٢٣۴").unwrap();
    assert_eq!(mci.plan_prefix, "91");
    assert_eq!(
        mci.original_operator().unwrap().name(Locale::Persian),
        "همراه اول"
    );
    let irancell = OperatorRegistry.by_prefix("۰۹۳۵").unwrap();
    assert_eq!(irancell.plan_prefix, "93");
    assert_eq!(irancell.assignment.unwrap().prefix, "935");
    assert_eq!(
        irancell.original_operator().unwrap().name(Locale::English),
        "Irancell"
    );
    assert_eq!(
        OperatorRegistry
            .by_prefix("0098-9981")
            .unwrap()
            .original_operator()
            .unwrap()
            .id,
        "shatel-mobile"
    );
    let historical = OperatorRegistry
        .by_number("09340001234")
        .unwrap()
        .assignment
        .unwrap();
    assert!(historical.historical);
    assert_eq!(historical.operator.id, "telekish");

    let allocated = OperatorRegistry.by_number("09983001234").unwrap();
    assert_eq!(allocated.plan_prefix, "99830");
    assert!(allocated.original_operator().is_none());
    assert!(
        OperatorRegistry
            .by_prefix("93")
            .unwrap()
            .original_operator()
            .is_none()
    );
    assert!(IranMobile::is_valid("09983001234"));
    assert!(OperatorRegistry.by_number("09060001234").is_none());
    assert!(OperatorRegistry.by_number("09420001234").is_none());
    assert!(OperatorRegistry.by_number("+97 912 000 1234").is_none());
    assert!(OperatorRegistry.by_number("0912").is_none());
    assert!(OperatorRegistry.by_prefix("9").is_none());
}

#[test]
fn data_is_versioned_and_identifiers_are_unambiguous() {
    assert_eq!(BANK_DATASET.version, "1.0.0");
    assert_eq!(MOBILE_DATASET.version, "1.0.0");
    let mut ids = HashSet::new();
    let mut iins = HashSet::new();
    let mut bank_codes = HashSet::new();
    for bank in BankRegistry.banks() {
        assert!(ids.insert(bank.id));
        assert!(!bank.name(Locale::English).is_empty() && !bank.name(Locale::Persian).is_empty());
        for iin in bank.card_iins {
            assert!(matches!(iin.len(), 6 | 8) && iin.bytes().all(|digit| digit.is_ascii_digit()));
            assert!(iins.insert(iin));
            assert_eq!(BankRegistry.by_iin(iin), Some(bank));
        }
        for code in bank.iban_codes {
            assert_eq!(code.len(), 3);
            assert!(code.bytes().all(|digit| digit.is_ascii_digit()));
            assert!(bank_codes.insert(code));
            assert_eq!(BankRegistry.by_iban_code(code), Some(bank));
        }
        if let BankStatus::Historical {
            successor: Some(successor),
        } = bank.status
        {
            assert_eq!(
                BankRegistry.by_id(successor).unwrap().status,
                BankStatus::Active
            );
        }
    }

    let mut operator_prefixes = HashSet::new();
    for assignment in OperatorRegistry.assignments() {
        assert!(operator_prefixes.insert(assignment.prefix));
        assert_eq!(
            OperatorRegistry
                .by_prefix(assignment.prefix)
                .unwrap()
                .assignment,
            Some(assignment)
        );
        assert!(!assignment.operator.name(Locale::English).is_empty());
        assert!(!assignment.operator.name(Locale::Persian).is_empty());
    }
}
