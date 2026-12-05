//! Thai number words.

const DIGITS: [&str; 10] = [
    "ศูนย์",
    "หนึ่ง",
    "สอง",
    "สาม",
    "สี่",
    "ห้า",
    "หก",
    "เจ็ด",
    "แปด",
    "เก้า",
];
const PLACES: [&str; 6] = ["", "สิบ", "ร้อย", "พัน", "หมื่น", "แสน"];
const MILLION: &str = "ล้าน";
const ONE_AFTER_TENS: &str = "เอ็ด";
const TWENTY: &str = "ยี่";
const BAHT: &str = "บาท";
const EXACT: &str = "ถ้วน";
const SATANG: &str = "สตางค์";
const POINT: &str = "จุด";
const MINUS: &str = "ลบ";

/// Writes a whole number given as digits, most significant first, without leading zeros. Writes
/// nothing for an empty slice.
///
/// ล้าน follows every group of six digits but the last, so 10^12 is หนึ่งล้านล้าน. A units digit of
/// 1 is เอ็ด only when the tens digit right before it is non-zero, as `BAHTTEXT` writes it: 11
/// สิบเอ็ด, 121 หนึ่งร้อยยี่สิบเอ็ด, but 101 หนึ่งร้อยหนึ่ง and 1,000,001 หนึ่งล้านหนึ่ง.
fn write_integer(text: &mut String, digits: &[u8]) {
    for (index, &digit) in digits.iter().enumerate() {
        let power = digits.len() - 1 - index;
        let place = power % 6;
        if digit != 0 {
            let name = DIGITS[usize::from(digit)];
            match (place, digit) {
                (0, 1) if index > 0 && digits[index - 1] != 0 => text.push_str(ONE_AFTER_TENS),
                (1, 1) => {}
                (1, 2) => text.push_str(TWENTY),
                _ => text.push_str(name),
            }
            text.push_str(PLACES[place]);
        }
        if place == 0 && power > 0 {
            text.push_str(MILLION);
        }
    }
}

/// `BAHTTEXT`'s wording for a rounded amount.
pub(crate) fn baht(negative: bool, integer: &[u8], satang: u8) -> String {
    if integer.is_empty() && satang == 0 {
        return format!("{}{BAHT}{EXACT}", DIGITS[0]);
    }

    let mut text = String::new();
    if negative {
        text.push_str(MINUS);
    }
    if !integer.is_empty() {
        write_integer(&mut text, integer);
        text.push_str(BAHT);
    }
    if satang == 0 {
        text.push_str(EXACT);
    } else {
        let digits = [satang / 10, satang % 10];
        let start = usize::from(digits[0] == 0);
        write_integer(&mut text, &digits[start..]);
        text.push_str(SATANG);
    }
    text
}

/// A plain number: the whole part in words, then จุด and each digit after the point.
pub(crate) fn number(negative: bool, integer: &[u8], fraction: &[u8]) -> String {
    let mut text = String::new();
    if negative {
        text.push_str(MINUS);
    }
    if integer.is_empty() {
        text.push_str(DIGITS[0]);
    } else {
        write_integer(&mut text, integer);
    }
    if !fraction.is_empty() {
        text.push_str(POINT);
        for &digit in fraction {
            text.push_str(DIGITS[usize::from(digit)]);
        }
    }
    text
}
