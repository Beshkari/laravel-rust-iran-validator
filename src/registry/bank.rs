use super::{DatasetVersion, bank_data::BANKS};
use crate::Locale;
use crate::digits::ascii_digit;
use crate::normalization::{Format, bounded_trim, canonicalize};
use std::borrow::Cow;

/// Version of the bundled bank registry.
pub const BANK_DATASET: DatasetVersion = DatasetVersion {
    version: "1.0.0",
    reviewed_on: "2026-12-18",
};

/// The institution's status in the bank snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankStatus {
    /// Listed as a separate institution in the reviewed payment report.
    Active,
    /// A former institution kept for historical attribution.
    Historical {
        /// Registry ID of the institution that took over, when documented.
        successor: Option<&'static str>,
    },
}

/// Bilingual metadata for an Iranian issuing institution.
#[derive(Debug, PartialEq, Eq)]
pub struct Bank {
    /// Stable, machine-readable registry ID.
    pub id: &'static str,
    /// English institution name.
    pub english_name: &'static str,
    /// Persian institution name.
    pub persian_name: &'static str,
    /// Lifecycle status as recorded in this snapshot.
    pub status: BankStatus,
    /// Documented card number prefixes.
    pub card_iins: &'static [&'static str],
    /// Three-digit Iranian domestic bank codes used inside IBANs.
    pub iban_codes: &'static [&'static str],
}

impl Bank {
    /// Returns the institution name in the requested language.
    #[must_use]
    pub const fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::English => self.english_name,
            Locale::Persian => self.persian_name,
        }
    }
}

/// Lookup service backed by the bundled bank snapshot.
#[derive(Debug, Default, Clone, Copy)]
pub struct BankRegistry;

impl BankRegistry {
    /// Returns all bundled institutions, including documented historical ones.
    #[must_use]
    pub const fn banks(&self) -> &'static [Bank] {
        BANKS
    }

    /// Looks up a stable registry ID.
    #[must_use]
    pub fn by_id(&self, id: &str) -> Option<&'static Bank> {
        BANKS.iter().find(|bank| bank.id == id)
    }

    /// Looks up a six- or eight-digit card IIN. More specific entries take priority.
    ///
    /// This snapshot contains six-digit assignments. An eight-digit input can
    /// match its documented six-digit parent.
    #[must_use]
    pub fn by_iin(&self, input: &str) -> Option<&'static Bank> {
        let digits = short_digits(input, 8)?;
        matches!(digits.len(), 6 | 8).then_some(())?;
        bank_for_card_prefix(&digits)
    }

    /// Looks up a three-digit bank code without dropping leading zeros.
    #[must_use]
    pub fn by_iban_code(&self, input: &str) -> Option<&'static Bank> {
        let digits = short_digits(input, 3)?;
        bank_for_iban_code(&digits)
    }

    /// Recognizes the issuer of a sixteen-digit card number based on its prefix.
    ///
    /// The lookup checks the input shape. Use [`crate::IranCardNumber`] for Luhn.
    #[must_use]
    pub fn by_card(&self, input: &str) -> Option<&'static Bank> {
        let digits = canonicalize(input, Format::CardNumber).ok()?;
        (digits.len() == 16).then_some(())?;
        bank_for_card_prefix(&digits)
    }

    /// Recognizes the institution named by an Iranian IBAN's domestic bank code.
    ///
    /// The lookup checks the input shape. Use [`crate::IranIban`] for MOD 97-10.
    #[must_use]
    pub fn by_iban(&self, input: &str) -> Option<&'static Bank> {
        let iban = canonicalize(input, Format::Iban).ok()?;
        (iban.len() == 26 && iban.starts_with("IR")).then_some(())?;
        bank_for_iban_code(&iban[4..7])
    }
}

pub(crate) fn bank_for_card_prefix(digits: &str) -> Option<&'static Bank> {
    for width in [8, 6].into_iter().filter(|width| *width <= LONGEST_IIN) {
        if let Some(prefix) = digits.get(..width)
            && let Some(bank) = BANKS.iter().find(|bank| bank.card_iins.contains(&prefix))
        {
            return Some(bank);
        }
    }
    None
}

pub(crate) fn bank_for_iban_code(code: &str) -> Option<&'static Bank> {
    BANKS.iter().find(|bank| bank.iban_codes.contains(&code))
}

fn short_digits(input: &str, max_digits: usize) -> Option<Cow<'_, str>> {
    let input = bounded_trim(input)?;
    // All supported decimal scripts here use at most two UTF-8 bytes per digit.
    (input.len() <= max_digits * 2).then_some(())?;
    if input.bytes().all(|byte| byte.is_ascii_digit()) {
        Some(Cow::Borrowed(input))
    } else {
        input
            .chars()
            .map(ascii_digit)
            .collect::<Option<String>>()
            .map(Cow::Owned)
    }
}

const LONGEST_IIN: usize = {
    let mut longest = 0;
    let mut bank_index = 0;
    while bank_index < BANKS.len() {
        let iins = BANKS[bank_index].card_iins;
        let mut iin_index = 0;
        while iin_index < iins.len() {
            if iins[iin_index].len() > longest {
                longest = iins[iin_index].len();
            }
            iin_index += 1;
        }
        bank_index += 1;
    }
    longest
};
