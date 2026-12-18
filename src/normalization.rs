use crate::digits::digit_and_script;
use crate::{InputFormat, ValidationError, ValidationErrorKind as Kind, ValidationPolicy};
use std::ops::RangeInclusive;

pub(crate) use crate::Identifier as Format;

/// Maximum raw UTF-8 input size, including outer whitespace and separators.
pub const MAX_INPUT_BYTES: usize = 256;

pub(crate) fn bounded_trim(input: &str) -> Option<&str> {
    (input.len() <= MAX_INPUT_BYTES).then(|| input.trim())
}

pub(crate) fn canonicalize(input: &str, format: Format) -> Result<String, ValidationError> {
    canonicalize_with(input, format, ValidationPolicy::default())
}

pub(crate) fn canonicalize_with(
    input: &str,
    format: Format,
    policy: ValidationPolicy,
) -> Result<String, ValidationError> {
    let error = |kind| ValidationError::new(format, kind);
    let trimmed = bounded_trim(input).ok_or_else(|| error(Kind::InvalidLength))?;
    if trimmed.is_empty() {
        return Err(error(Kind::Empty));
    }
    let strict = policy.input_format == InputFormat::Strict;
    if strict && trimmed != input {
        return Err(error(Kind::NonCanonicalFormat));
    }
    let input = trimmed;

    let is_phone = matches!(format, Format::Mobile | Format::Landline);
    let limit = match format {
        Format::NationalId | Format::PostalCode => 10,
        Format::LegalEntityId => 11,
        Format::Mobile | Format::Landline | Format::EconomicCode => 14,
        Format::CardNumber => 16,
        Format::Iban => 26,
        Format::PassportNumber => 9,
    };
    let letter_count = match format {
        Format::Iban => 2,
        Format::PassportNumber => 1,
        _ => 0,
    };
    let capacity = if is_phone {
        limit
    } else {
        input.len().min(limit)
    };
    let mut output = String::with_capacity(capacity);
    let mut after_separator = false;
    for character in input.chars() {
        let position = output.len();
        if matches!(character, ' ' | '-') {
            if strict {
                return Err(error(Kind::NonCanonicalFormat));
            }
            if after_separator || !separator_allowed(format, character, &output) {
                return Err(error(Kind::InvalidSeparator));
            }
            after_separator = true;
            continue;
        }

        let ascii = match character {
            '+' if is_phone && position == 0 => '+',
            letter if position < letter_count && letter.is_ascii_alphabetic() => {
                if strict && letter.is_ascii_lowercase() {
                    return Err(error(Kind::NonCanonicalFormat));
                }
                letter.to_ascii_uppercase()
            }
            digit => {
                let (ascii, script) =
                    digit_and_script(digit).ok_or_else(|| error(Kind::InvalidCharacter))?;
                if !policy.numerals.contains(script) {
                    return Err(error(Kind::UnsupportedNumeralSystem));
                }
                ascii
            }
        };
        if position == limit {
            return Err(error(Kind::InvalidLength));
        }
        output.push(ascii);
        after_separator = false;
    }
    if after_separator {
        return Err(error(Kind::InvalidSeparator));
    }
    Ok(output)
}

pub(crate) fn require_canonical_phone(
    is_canonical: bool,
    format: Format,
    policy: ValidationPolicy,
) -> Result<(), ValidationError> {
    if policy.input_format == InputFormat::Strict && !is_canonical {
        return Err(ValidationError::new(format, Kind::NonCanonicalFormat));
    }
    Ok(())
}

pub(crate) fn into_e164(mut canonical: String, national_length: usize) -> String {
    if !canonical.starts_with("+98") {
        let prefix_length = canonical.len() - national_length;
        canonical.replace_range(..prefix_length, "+98");
    }
    canonical
}

fn separator_allowed(format: Format, separator: char, output: &str) -> bool {
    match format {
        Format::NationalId => matches!(output.len(), 3 | 9),
        Format::Mobile | Format::Landline => {
            output.as_bytes().last().is_some_and(u8::is_ascii_digit)
        }
        Format::CardNumber => matches!(output.len(), 4 | 8 | 12),
        Format::Iban => separator == ' ' && matches!(output.len(), 4 | 8 | 12 | 16 | 20 | 24),
        Format::PostalCode => output.len() == 5,
        Format::LegalEntityId | Format::EconomicCode | Format::PassportNumber => false,
    }
}

pub(crate) fn iranian_phone_nsn(
    canonical: &str,
    format: Format,
    national_lengths: RangeInclusive<usize>,
) -> Result<&str, ValidationError> {
    let prefix_error = || ValidationError::new(format, Kind::InvalidPrefix);
    let national = if canonical.starts_with('+') {
        canonical.strip_prefix("+98").ok_or_else(prefix_error)?
    } else if canonical.starts_with("00") {
        canonical.strip_prefix("0098").ok_or_else(prefix_error)?
    } else if canonical.starts_with("98") && national_lengths.contains(&(canonical.len() - 2)) {
        &canonical[2..]
    } else {
        canonical.strip_prefix('0').unwrap_or(canonical)
    };
    if !national_lengths.contains(&national.len()) {
        return Err(ValidationError::new(format, Kind::InvalidLength));
    }
    Ok(national)
}

pub(crate) fn require_length(
    input: &str,
    length: usize,
    format: Format,
) -> Result<(), ValidationError> {
    if input.len() == length {
        Ok(())
    } else {
        Err(ValidationError::new(format, Kind::InvalidLength))
    }
}
