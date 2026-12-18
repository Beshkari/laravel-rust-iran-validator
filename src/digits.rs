use crate::NumeralSystems;

pub(crate) fn ascii_digit(character: char) -> Option<char> {
    digit_and_script(character).map(|(digit, _)| digit)
}

pub(crate) fn digit_and_script(character: char) -> Option<(char, NumeralSystems)> {
    let (zero, script) = match character {
        '0'..='9' => return Some((character, NumeralSystems::ASCII)),
        '٠'..='٩' => ('٠', NumeralSystems::ARABIC_INDIC),
        '۰'..='۹' => ('۰', NumeralSystems::PERSIAN),
        _ => return None,
    };
    let offset = character as u32 - zero as u32;
    char::from_u32(u32::from(b'0') + offset).map(|digit| (digit, script))
}

pub(crate) fn decimal_value(digit: u8) -> u16 {
    u16::from(digit - b'0')
}
