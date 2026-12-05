//! Amounts and the text Excel's `BAHTTEXT` writes for them. The PHP gist this crate grew out of has
//! no tests, so the table is written from `BAHTTEXT`'s rules.

use baht_text::{Amount, baht_text, number_text};
use laravel::numeric::Decimal;

fn amount(text: &str) -> Amount {
    text.parse()
        .unwrap_or_else(|error| panic!("{text} should parse: {error}"))
}

fn assert_baht_text(cases: &[(&str, &str)]) {
    for (text, expected) in cases {
        assert_eq!(amount(text).baht_text(), *expected, "{text}");
    }
}

#[test]
fn writes_whole_amounts() {
    assert_baht_text(&[
        ("0", "ศูนย์บาทถ้วน"),
        ("1", "หนึ่งบาทถ้วน"),
        ("2", "สองบาทถ้วน"),
        ("10", "สิบบาทถ้วน"),
        ("11", "สิบเอ็ดบาทถ้วน"),
        ("12", "สิบสองบาทถ้วน"),
        ("19", "สิบเก้าบาทถ้วน"),
        ("20", "ยี่สิบบาทถ้วน"),
        ("21", "ยี่สิบเอ็ดบาทถ้วน"),
        ("29", "ยี่สิบเก้าบาทถ้วน"),
        ("31", "สามสิบเอ็ดบาทถ้วน"),
        ("99", "เก้าสิบเก้าบาทถ้วน"),
        ("100", "หนึ่งร้อยบาทถ้วน"),
        ("101", "หนึ่งร้อยหนึ่งบาทถ้วน"),
        ("111", "หนึ่งร้อยสิบเอ็ดบาทถ้วน"),
        ("121", "หนึ่งร้อยยี่สิบเอ็ดบาทถ้วน"),
        ("1001", "หนึ่งพันหนึ่งบาทถ้วน"),
        ("1011", "หนึ่งพันสิบเอ็ดบาทถ้วน"),
        ("10001", "หนึ่งหมื่นหนึ่งบาทถ้วน"),
        ("211", "สองร้อยสิบเอ็ดบาทถ้วน"),
        ("1234", "หนึ่งพันสองร้อยสามสิบสี่บาทถ้วน"),
        ("100000", "หนึ่งแสนบาทถ้วน"),
        ("999999", "เก้าแสนเก้าหมื่นเก้าพันเก้าร้อยเก้าสิบเก้าบาทถ้วน"),
    ]);
}

#[test]
fn writes_millions_once_per_group_of_six_digits() {
    assert_baht_text(&[
        ("1000000", "หนึ่งล้านบาทถ้วน"),
        ("1000001", "หนึ่งล้านหนึ่งบาทถ้วน"),
        ("1000010", "หนึ่งล้านสิบบาทถ้วน"),
        ("10000000", "สิบล้านบาทถ้วน"),
        ("11000000", "สิบเอ็ดล้านบาทถ้วน"),
        ("21000001", "ยี่สิบเอ็ดล้านหนึ่งบาทถ้วน"),
        ("101000000", "หนึ่งร้อยหนึ่งล้านบาทถ้วน"),
        ("1000000000000", "หนึ่งล้านล้านบาทถ้วน"),
        ("1000000000001", "หนึ่งล้านล้านหนึ่งบาทถ้วน"),
        ("1500000000000", "หนึ่งล้านห้าแสนล้านบาทถ้วน"),
        ("1000000000000000000", "หนึ่งล้านล้านล้านบาทถ้วน"),
        (
            "1000000000000000000000000000000000000",
            "หนึ่งล้านล้านล้านล้านล้านล้านบาทถ้วน",
        ),
    ]);
}

#[test]
fn writes_satang() {
    assert_baht_text(&[
        ("123456.75", "หนึ่งแสนสองหมื่นสามพันสี่ร้อยห้าสิบหกบาทเจ็ดสิบห้าสตางค์"),
        (
            "1234567.89",
            "หนึ่งล้านสองแสนสามหมื่นสี่พันห้าร้อยหกสิบเจ็ดบาทแปดสิบเก้าสตางค์",
        ),
        ("1.01", "หนึ่งบาทหนึ่งสตางค์"),
        ("100.10", "หนึ่งร้อยบาทสิบสตางค์"),
        ("21.21", "ยี่สิบเอ็ดบาทยี่สิบเอ็ดสตางค์"),
        ("1000000.50", "หนึ่งล้านบาทห้าสิบสตางค์"),
        ("5.00", "ห้าบาทถ้วน"),
    ]);
}

#[test]
fn an_amount_under_one_baht_has_no_baht_part() {
    assert_baht_text(&[
        ("0.01", "หนึ่งสตางค์"),
        ("0.11", "สิบเอ็ดสตางค์"),
        ("0.25", "ยี่สิบห้าสตางค์"),
        ("0.5", "ห้าสิบสตางค์"),
        ("0.50", "ห้าสิบสตางค์"),
        ("0.00", "ศูนย์บาทถ้วน"),
    ]);
}

#[test]
fn rounds_satang_half_away_from_zero() {
    assert_baht_text(&[
        ("0.004", "ศูนย์บาทถ้วน"),
        ("0.005", "หนึ่งสตางค์"),
        ("0.994", "เก้าสิบเก้าสตางค์"),
        ("0.995", "หนึ่งบาทถ้วน"),
        ("0.999", "หนึ่งบาทถ้วน"),
        ("2.675", "สองบาทหกสิบแปดสตางค์"),
        ("9.995", "สิบบาทถ้วน"),
        ("999999.995", "หนึ่งล้านบาทถ้วน"),
        ("-2.675", "ลบสองบาทหกสิบแปดสตางค์"),
    ]);
}

#[test]
fn writes_negative_amounts_with_lop() {
    assert_baht_text(&[
        ("-1", "ลบหนึ่งบาทถ้วน"),
        ("-1234.5", "ลบหนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์"),
        ("-0.5", "ลบห้าสิบสตางค์"),
        // Rounds to zero, so there is nothing to be negative.
        ("-0.004", "ศูนย์บาทถ้วน"),
        ("-0", "ศูนย์บาทถ้วน"),
    ]);
}

#[test]
fn writes_amounts_at_the_integer_limits() {
    let u64_max =
        "สิบแปดล้านสี่แสนสี่หมื่นหกพันเจ็ดร้อยสี่สิบสี่ล้านเจ็ดหมื่นสามพันเจ็ดร้อยเก้าล้านห้าแสนห้าหมื่นหนึ่งพันหกร้อยสิบห้า";

    assert_eq!(baht_text(u64::MAX), format!("{u64_max}บาทถ้วน"));
    assert_eq!(
        amount("18446744073709551615.99").baht_text(),
        format!("{u64_max}บาทเก้าสิบเก้าสตางค์")
    );
    assert_eq!(
        baht_text(i64::MIN),
        "ลบเก้าล้านสองแสนสองหมื่นสามพันสามร้อยเจ็ดสิบสองล้านสามหมื่นหกพันแปดร้อยห้าสิบสี่ล้านเจ็ดแสนเจ็ดหมื่นห้าพันแปดร้อยแปดบาทถ้วน"
    );
    assert_eq!(
        baht_text(u128::MAX),
        amount(&u128::MAX.to_string()).baht_text()
    );
    assert_eq!(
        baht_text(i128::MIN),
        amount(&i128::MIN.to_string()).baht_text()
    );
}

#[test]
fn number_text_reads_digits_after_the_point_one_by_one() {
    for (text, expected) in [
        ("0", "ศูนย์"),
        ("1", "หนึ่ง"),
        ("101", "หนึ่งร้อยหนึ่ง"),
        ("1000001", "หนึ่งล้านหนึ่ง"),
        ("1000000000000", "หนึ่งล้านล้าน"),
        ("123.45", "หนึ่งร้อยยี่สิบสามจุดสี่ห้า"),
        ("0.5", "ศูนย์จุดห้า"),
        ("1.50", "หนึ่งจุดห้า"),
        ("2.00", "สอง"),
        ("0.999", "ศูนย์จุดเก้าเก้าเก้า"),
        ("-21.05", "ลบยี่สิบเอ็ดจุดศูนย์ห้า"),
        ("1000000.25", "หนึ่งล้านจุดสองห้า"),
        ("-0.0", "ศูนย์"),
    ] {
        assert_eq!(amount(text).number_text(), expected, "{text}");
    }
}

#[test]
fn takes_decimals_and_integers() {
    let total: Decimal = "1234.50".parse().unwrap();
    let expected = "หนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์";

    assert_eq!(baht_text(&total), expected);
    assert_eq!(baht_text(total.clone()), expected);
    assert_eq!(baht_text(Amount::from(&total)), expected);
    assert_eq!(baht_text(Decimal::from(0)), "ศูนย์บาทถ้วน");
    assert_eq!(
        baht_text(Decimal::from(5) / Decimal::from(4)),
        "หนึ่งบาทยี่สิบห้าสตางค์"
    );
    assert_eq!(number_text(&total), "หนึ่งพันสองร้อยสามสิบสี่จุดห้า");

    assert_eq!(baht_text(21_u8), "ยี่สิบเอ็ดบาทถ้วน");
    assert_eq!(baht_text(-21_i16), "ลบยี่สิบเอ็ดบาทถ้วน");
    assert_eq!(baht_text(101_i32), "หนึ่งร้อยหนึ่งบาทถ้วน");
    assert_eq!(baht_text(101_u32), "หนึ่งร้อยหนึ่งบาทถ้วน");
    assert_eq!(baht_text(1_000_001_i64), "หนึ่งล้านหนึ่งบาทถ้วน");
    assert_eq!(baht_text(1_000_001_usize), "หนึ่งล้านหนึ่งบาทถ้วน");
}

#[test]
fn reads_decimal_text() {
    assert_eq!(amount("+12.340"), amount("12.34"));
    assert_eq!(amount("1.50").to_string(), "1.5");
    assert_eq!(amount("-0.00").to_string(), "0");
    assert_eq!(amount("1e3").baht_text(), "หนึ่งพันบาทถ้วน");
    assert_eq!(amount("25E-2").baht_text(), "ยี่สิบห้าสตางค์");
    assert_eq!(
        Amount::try_from("100.10").unwrap().baht_text(),
        "หนึ่งร้อยบาทสิบสตางค์"
    );
    assert_eq!(
        Amount::try_from(&"7".to_owned()).unwrap().baht_text(),
        "เจ็ดบาทถ้วน"
    );
}

#[test]
fn invalid_text_is_an_error() {
    for text in [
        "", " ", "abc", "1,234.50", " 12", "12 ", "๑๒", "1.2.3", "--1", "1e", ".", "฿100", "NaN",
        "inf",
    ] {
        let error = text.parse::<Amount>().expect_err(text);
        assert!(error.to_string().contains("can't read"), "{text}: {error}");
    }
}

#[test]
fn floats_convert_through_their_decimal_text() {
    let text = |value: f64| Amount::try_from(value).unwrap().baht_text();

    assert_eq!(text(21.21), "ยี่สิบเอ็ดบาทยี่สิบเอ็ดสตางค์");
    assert_eq!(text(0.1), "สิบสตางค์");
    // 0.30000000000000004, which rounds back to 30 satang.
    assert_eq!(text(0.1 + 0.2), "สามสิบสตางค์");
    assert_eq!(text(-1234.5), "ลบหนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์");
    assert_eq!(text(1e18), "หนึ่งล้านล้านล้านบาทถ้วน");
    assert_eq!(text(-0.0), "ศูนย์บาทถ้วน");
    assert_eq!(Amount::try_from(0.1).unwrap().to_string(), "0.1");

    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = Amount::try_from(value).expect_err("not finite");
        assert!(error.to_string().contains("finite"), "{error}");
    }
}
