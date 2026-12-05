# Thai baht text for Laravel for Rust

[![Latest Version on crates.io](https://img.shields.io/crates/v/baht-text-laravel-rust.svg?style=flat-square)](https://crates.io/crates/baht-text-laravel-rust)
[![Tests](https://img.shields.io/github/actions/workflow/status/phattarachai/baht-text-rust/ci.yml?branch=main&label=tests&style=flat-square)](https://github.com/phattarachai/baht-text-rust/actions/workflows/ci.yml?query=branch%3Amain)
[![docs.rs](https://img.shields.io/docsrs/baht-text-laravel-rust?style=flat-square&logo=docs.rs)](https://docs.rs/baht-text-laravel-rust)
[![Rust Version](https://img.shields.io/crates/msrv/baht-text-laravel-rust?style=flat-square&label=rust&logo=rust&logoColor=white)](https://crates.io/crates/baht-text-laravel-rust)
![Laravel for Rust Version](https://img.shields.io/badge/laravel--rust-0.2%2B-FF2D20?style=flat-square&logo=laravel&logoColor=white)
[![Total Downloads](https://img.shields.io/crates/d/baht-text-laravel-rust.svg?style=flat-square)](https://crates.io/crates/baht-text-laravel-rust)

Thai baht amounts in words for [Laravel for Rust](https://laravel.com/rust), the way Excel's
`BAHTTEXT` writes them on invoices and receipts: `123456.75` becomes
หนึ่งแสนสองหมื่นสามพันสี่ร้อยห้าสิบหกบาทเจ็ดสิบห้าสตางค์.

It works on exact decimals, so the satang an accountant checks against Excel never drift through
a float. It grew out of the PHP
[baht_text gist](https://gist.github.com/phattarachai/b3ca8bee99983fe05945de63de89dff1) and
fixes its bugs along the way. For Thai dates, see
[thaidate-laravel-rust](https://crates.io/crates/thaidate-laravel-rust); for Thai ID numbers,
[thai-id-card-validation-laravel-rust](https://crates.io/crates/thai-id-card-validation-laravel-rust).

- [Installation](#installation)
- [Writing amounts](#writing-amounts)
- [What it accepts](#what-it-accepts)
- [Plain numbers](#plain-numbers)
- [In views](#in-views)
- [How it matches BAHTTEXT](#how-it-matches-bahttext)
- [Testing](#testing)

## Installation

Requires Rust 1.99+ and `laravel-rust` 0.2 or later.

```sh
cargo add baht-text-laravel-rust
```

The library is imported as `baht_text`. Register the provider to get the view filter; the
functions work without it:

```rust
use laravel::{Application, config::Env};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(baht_text::service_provider());
    })
    .create();
# let _ = app;
```

The `minijinja` feature, on by default, adds the view filter and the provider. Turn default
features off if the application has no MiniJinja views.

## Writing amounts

`baht_text()` takes a `Decimal`, the framework's type for money columns, or any integer:

```rust
use laravel::numeric::Decimal;

let total: Decimal = "123456.75".parse()?;

assert_eq!(
    baht_text::baht_text(&total),
    "หนึ่งแสนสองหมื่นสามพันสี่ร้อยห้าสิบหกบาทเจ็ดสิบห้าสตางค์"
);
assert_eq!(baht_text::baht_text(1234), "หนึ่งพันสองร้อยสามสิบสี่บาทถ้วน");
assert_eq!(baht_text::baht_text(0), "ศูนย์บาทถ้วน");
# Ok::<(), Box<dyn std::error::Error>>(())
```

Satang are rounded to two places, half away from zero, and an amount under one baht has no baht
part, as in `BAHTTEXT`:

```rust
use baht_text::Amount;

let text = |amount: &str| amount.parse::<Amount>().map(|amount| amount.baht_text());

assert_eq!(text("0.50")?, "ห้าสิบสตางค์");
assert_eq!(text("100.10")?, "หนึ่งร้อยบาทสิบสตางค์");
assert_eq!(text("0.999")?, "หนึ่งบาทถ้วน");
assert_eq!(text("-1234.5")?, "ลบหนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์");
# Ok::<(), baht_text::Error>(())
```

## What it accepts

`Amount` is the exact decimal the words are written from. `baht_text()` and `number_text()` take
anything that converts into one:

- a `laravel::numeric::Decimal`, or a reference to one
- any integer, `i8` to `i128` and `u8` to `u128`, so `u64::MAX` works

Text such as a form field or a CSV cell is parsed, and invalid text is an error rather than a
panic. It reads what `Decimal` reads: an optional sign, digits with at most one point, and an
optional exponent. Thousands separators, spaces and Thai digits are errors.

```rust
use baht_text::Amount;

let amount: Amount = "1234.50".parse()?;
assert_eq!(amount.baht_text(), "หนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์");

assert!("1,234.50".parse::<Amount>().is_err());
assert!(Amount::try_from("ห้าบาท").is_err());
# Ok::<(), baht_text::Error>(())
```

A float converts through its decimal text, never through float arithmetic. Rust writes a float as
the shortest decimal that reads back as the same float, so `0.1` is the amount `0.1`. A sum that
has already drifted keeps its drift (`0.1 + 0.2` is `0.30000000000000004`), which the satang
rounding usually hides. `NaN` and the infinities are errors. Prefer `Decimal` for money.

```rust
use baht_text::Amount;

assert_eq!(Amount::try_from(21.21)?.baht_text(), "ยี่สิบเอ็ดบาทยี่สิบเอ็ดสตางค์");
assert!(Amount::try_from(f64::NAN).is_err());
# Ok::<(), baht_text::Error>(())
```

## Plain numbers

`number_text()` writes a number with no unit and reads the digits after จุด one by one, for rates,
quantities and the like. Nothing is rounded, and trailing zeros after the point are dropped:

```rust
use baht_text::Amount;

assert_eq!(baht_text::number_text("123.45".parse::<Amount>()?), "หนึ่งร้อยยี่สิบสามจุดสี่ห้า");
assert_eq!(baht_text::number_text("0.50".parse::<Amount>()?), "ศูนย์จุดห้า");
assert_eq!(baht_text::number_text(1_000_001), "หนึ่งล้านหนึ่ง");
# Ok::<(), baht_text::Error>(())
```

## In views

With the provider registered, MiniJinja views get a `baht_text` filter. It reads an integer, a
float, or decimal text, which is how a `Decimal` field serializes, and prints nothing for null:

```text
{{ invoice.total|baht_text }}               → หนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์
{{ invoice.total|baht_text(unit=false) }}   → หนึ่งพันสองร้อยสามสิบสี่จุดห้า
```

`unit=false` writes what `number_text()` writes. Text that isn't a number stops the render with an
error.

## How it matches BAHTTEXT

Accountants check these amounts against Excel's `BAHTTEXT`, so that is the reference:

- ล้าน follows every group of six digits, so 10^12 is หนึ่งล้านล้าน and 1.5 × 10^12 is
  หนึ่งล้านห้าแสนล้าน.
- A units digit of 1 is เอ็ด only when the tens digit before it is non-zero: 11 สิบเอ็ด,
  21 ยี่สิบเอ็ด, 121 หนึ่งร้อยยี่สิบเอ็ด. Otherwise it is หนึ่ง: 1 หนึ่ง, 101 หนึ่งร้อยหนึ่ง,
  1,000,001 หนึ่งล้านหนึ่ง.
- 20 to 29 start with ยี่สิบ, and 10 to 19 with สิบ, not หนึ่งสิบ.
- Zero is ศูนย์บาทถ้วน, and a whole amount ends with บาทถ้วน.
- Satang are rounded to two places, half away from zero, then written as a number of their own:
  `0.01` is หนึ่งสตางค์ and `0.21` is ยี่สิบเอ็ดสตางค์. An amount under one baht has no baht part.
- A negative amount starts with ลบ. One that rounds to zero, such as `-0.001`, is ศูนย์บาทถ้วน.

Excel holds every amount as a binary float; this crate rounds the exact decimal it is given, so
`2.675` is always สองบาทหกสิบแปดสตางค์. Amounts with a third decimal place that lands exactly on a
half are the only place the two could disagree.

## Testing

```sh
cargo test --all-targets --all-features
cargo test --all-targets --no-default-features
cargo test --doc --all-features
```

The amounts and their expected text live in `tests/baht_text.rs`; `tests/provider.rs` covers the
provider and the view filter.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).

## ผู้พัฒนา

พัฒนาและดูแลโดย [บริษัท ภัทรชัย อาร์ทิซาน จำกัด](https://phattarachai.dev) (Phattarachai Artisan)
บริษัทที่ปรึกษาและพัฒนาเว็บ ที่เรียนรู้และแบ่งปันกับชุมชน Laravel
แพ็กเกจนี้แบ่งปันให้ชุมชนนำไปใช้และต่อยอดได้อย่างอิสระ

ดูแพ็กเกจอื่นของเราได้ที่ [phattarachai.dev/open-source](https://phattarachai.dev/open-source)
