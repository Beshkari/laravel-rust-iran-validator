//! Built-in Persian and English labels and messages.

use crate::{Identifier, ValidationErrorKind};
use std::{error::Error, fmt, str::FromStr};

/// Language used for built-in validation messages.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// English (`en`).
    #[default]
    English,
    /// Persian (`fa`).
    Persian,
}

/// A locale code outside this crate's supported set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownLocale;

impl fmt::Display for UnknownLocale {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Use the locale code en, fa, or fa-IR.")
    }
}

impl Error for UnknownLocale {}

impl FromStr for Locale {
    type Err = UnknownLocale;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let code = input.trim();
        if code.eq_ignore_ascii_case("en") {
            Ok(Self::English)
        } else if code.eq_ignore_ascii_case("fa") || code.eq_ignore_ascii_case("fa-IR") {
            Ok(Self::Persian)
        } else {
            Err(UnknownLocale)
        }
    }
}

impl Identifier {
    /// Returns the localized name of this identifier.
    pub const fn label(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::NationalId, Locale::English) => "Iranian national ID",
            (Self::NationalId, Locale::Persian) => "کد ملی",
            (Self::Mobile, Locale::English) => "Iranian mobile number",
            (Self::Mobile, Locale::Persian) => "شمارهٔ همراه ایران",
            (Self::CardNumber, Locale::English) => "Iranian bank card number",
            (Self::CardNumber, Locale::Persian) => "شمارهٔ کارت بانکی",
            (Self::Iban, Locale::English) => "Iranian IBAN",
            (Self::Iban, Locale::Persian) => "شمارهٔ شبا",
            (Self::PostalCode, Locale::English) => "Iranian postal code",
            (Self::PostalCode, Locale::Persian) => "کد پستی ایران",
            (Self::LegalEntityId, Locale::English) => "Iranian legal entity national ID",
            (Self::LegalEntityId, Locale::Persian) => "شناسهٔ ملی شخص حقوقی",
            (Self::EconomicCode, Locale::English) => "Iranian economic code",
            (Self::EconomicCode, Locale::Persian) => "شمارهٔ اقتصادی",
            (Self::Landline, Locale::English) => "Iranian landline number",
            (Self::Landline, Locale::Persian) => "شمارهٔ تلفن ثابت ایران",
            (Self::PassportNumber, Locale::English) => "Iranian passport number",
            (Self::PassportNumber, Locale::Persian) => "شمارهٔ گذرنامهٔ ایران",
        }
    }
}

impl ValidationErrorKind {
    /// Returns the localized explanation for this error kind.
    pub const fn message(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Empty, Locale::English) => "Enter a value.",
            (Self::Empty, Locale::Persian) => "یک مقدار وارد کنید.",
            (Self::InvalidCharacter, Locale::English) => {
                "The value contains an unsupported character."
            }
            (Self::InvalidCharacter, Locale::Persian) => "مقدار واردشده نویسهٔ نامعتبر دارد.",
            (Self::InvalidSeparator, Locale::English) => {
                "The value uses an unsupported separator or grouping."
            }
            (Self::InvalidSeparator, Locale::Persian) => "جداکننده یا گروه‌بندی رقم‌ها معتبر نیست.",
            (Self::InvalidLength, Locale::English) => "The value has an invalid length.",
            (Self::InvalidLength, Locale::Persian) => "طول مقدار واردشده معتبر نیست.",
            (Self::InvalidPrefix, Locale::English) => "The value has an unsupported prefix.",
            (Self::InvalidPrefix, Locale::Persian) => "پیش‌شمارهٔ مقدار واردشده معتبر نیست.",
            (Self::InvalidChecksum, Locale::English) => "The check digits do not match.",
            (Self::InvalidChecksum, Locale::Persian) => "رقم کنترل با مقدار واردشده سازگار نیست.",
            (Self::Placeholder, Locale::English) => "Enter a value other than a placeholder.",
            (Self::Placeholder, Locale::Persian) => "به‌جای مقدار نمونه، یک مقدار معتبر وارد کنید.",
            (Self::UnsupportedNumeralSystem, Locale::English) => "Use an allowed digit script.",
            (Self::UnsupportedNumeralSystem, Locale::Persian) => "از رقم‌های مجاز استفاده کنید.",
            (Self::NonCanonicalFormat, Locale::English) => "Use the canonical input format.",
            (Self::NonCanonicalFormat, Locale::Persian) => "مقدار را در قالب استاندارد وارد کنید.",
            (Self::UnknownReference, Locale::English) => {
                "The bank or original operator is absent from the reference data."
            }
            (Self::UnknownReference, Locale::Persian) => {
                "بانک یا اپراتور اولیه در داده‌های مرجع ثبت نشده است."
            }
        }
    }
}
