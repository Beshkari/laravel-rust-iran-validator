//! Mobile numbering facts transcribed from the sources in docs/reference-data.md.
//!
//! Both tables must remain sorted by prefix for binary search.

use super::operator::{Operator, OperatorAssignment};

// Iran CRA 24 August 2026 communication, published by the ITU on 1 October.
pub(super) const MOBILE_PREFIXES: &[&str] = &[
    "900", "901", "902", "903", "904", "905", "91", "920", "921", "922", "923", "93", "990", "991",
    "992", "993", "994", "99510", "99550", "996", "9981", "9982", "99830", "99831", "99832",
    "99888", "99900", "99901", "99902", "99903", "9991", "99921", "99930", "99931", "99932",
    "99933", "99934", "9995", "99969", "99977", "9998", "9999",
];

const MCI: Operator = Operator {
    id: "mci",
    english_name: "Mobile Communications Company of Iran (MCI)",
    persian_name: "همراه اول",
};
const IRANCELL: Operator = Operator {
    id: "irancell",
    english_name: "Irancell",
    persian_name: "ایرانسل",
};
const RIGHTEL: Operator = Operator {
    id: "rightel",
    english_name: "RighTel",
    persian_name: "رایتل",
};
const ESPADAN: Operator = Operator {
    id: "espadan",
    english_name: "Espadan",
    persian_name: "اسپادان",
};
const TALIYA: Operator = Operator {
    id: "taliya",
    english_name: "Taliya",
    persian_name: "تالیا",
};
const TELEKISH: Operator = Operator {
    id: "telekish",
    english_name: "TeleKish",
    persian_name: "تله‌کیش",
};
const SHATEL: Operator = Operator {
    id: "shatel-mobile",
    english_name: "Shatel Mobile",
    persian_name: "شاتل موبایل",
};
const APTEL: Operator = Operator {
    id: "aptel",
    english_name: "Aptel",
    persian_name: "آپتل",
};

const fn assignment(prefix: &'static str, operator: &'static Operator) -> OperatorAssignment {
    OperatorAssignment {
        prefix,
        operator,
        historical: false,
    }
}

const fn historical(prefix: &'static str, operator: &'static Operator) -> OperatorAssignment {
    OperatorAssignment {
        prefix,
        operator,
        historical: true,
    }
}

pub(super) const OPERATOR_ASSIGNMENTS: &[OperatorAssignment] = &[
    assignment("900", &IRANCELL),
    assignment("901", &IRANCELL),
    assignment("902", &IRANCELL),
    assignment("903", &IRANCELL),
    assignment("904", &IRANCELL),
    assignment("905", &IRANCELL),
    assignment("91", &MCI),
    assignment("920", &RIGHTEL),
    assignment("921", &RIGHTEL),
    assignment("922", &RIGHTEL),
    assignment("923", &RIGHTEL),
    assignment("930", &IRANCELL),
    historical("931", &ESPADAN),
    historical("932", &TALIYA),
    assignment("933", &IRANCELL),
    historical("934", &TELEKISH),
    assignment("935", &IRANCELL),
    assignment("936", &IRANCELL),
    assignment("937", &IRANCELL),
    assignment("938", &IRANCELL),
    assignment("939", &IRANCELL),
    assignment("990", &MCI),
    assignment("991", &MCI),
    assignment("992", &MCI),
    assignment("993", &MCI),
    assignment("994", &MCI),
    assignment("9981", &SHATEL),
    assignment("9982", &SHATEL),
    assignment("9991", &APTEL),
];
