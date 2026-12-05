#![doc = include_str!("../README.md")]

mod amount;
mod error;
#[cfg(feature = "minijinja")]
mod view;
mod words;

pub use crate::amount::Amount;
pub use crate::error::Error;

/// Writes an amount of baht in Thai words, as Excel's `BAHTTEXT` does.
///
/// - Satang are rounded to two places, half away from zero, on the exact decimal: `0.995` is
///   หนึ่งบาทถ้วน.
/// - A whole amount ends with บาทถ้วน, and zero is ศูนย์บาทถ้วน.
/// - An amount under one baht has no baht part: `0.50` is ห้าสิบสตางค์.
/// - A negative amount starts with ลบ, unless it rounds to zero.
/// - ล้าน follows every group of six digits, so 10^12 is หนึ่งล้านล้าน.
/// - A units digit of 1 is เอ็ด only after a non-zero tens digit: สิบเอ็ด and หนึ่งร้อยยี่สิบเอ็ด,
///   but หนึ่งร้อยหนึ่ง and หนึ่งล้านหนึ่ง.
///
/// It takes anything that converts into an [`Amount`]: a [`laravel::numeric::Decimal`], a
/// reference to one, or any integer. Parse text into an [`Amount`] first.
///
/// ```
/// use laravel::numeric::Decimal;
///
/// let total: Decimal = "123456.75".parse()?;
///
/// assert_eq!(
///     baht_text::baht_text(&total),
///     "หนึ่งแสนสองหมื่นสามพันสี่ร้อยห้าสิบหกบาทเจ็ดสิบห้าสตางค์"
/// );
/// assert_eq!(baht_text::baht_text(101), "หนึ่งร้อยหนึ่งบาทถ้วน");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn baht_text(amount: impl Into<Amount>) -> String {
    amount.into().baht_text()
}

/// Writes a number in Thai words with no unit, reading the digits after the point one by one, like
/// the PHP version's `include_unit: false`.
///
/// Nothing is rounded. Trailing zeros after the point are dropped, so `1.50` is หนึ่งจุดห้า.
///
/// ```
/// use baht_text::Amount;
///
/// let rate: Amount = "123.45".parse()?;
///
/// assert_eq!(baht_text::number_text(&rate), "หนึ่งร้อยยี่สิบสามจุดสี่ห้า");
/// assert_eq!(baht_text::number_text(-21), "ลบยี่สิบเอ็ด");
/// # Ok::<(), baht_text::Error>(())
/// ```
#[must_use]
pub fn number_text(amount: impl Into<Amount>) -> String {
    amount.into().number_text()
}

/// Registers the `baht_text` MiniJinja filter with the application.
///
/// [`baht_text()`], [`number_text()`] and [`Amount`] work without the provider.
#[cfg(feature = "minijinja")]
pub fn service_provider() -> spatie_package_tools::Package {
    spatie_package_tools::Package::new("baht-text").register(|app| {
        app.views().minijinja(view::register);
    })
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
