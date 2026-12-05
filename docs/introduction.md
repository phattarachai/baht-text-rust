---
title: Introduction
weight: 1
---

This package writes Thai baht amounts in words for Laravel for Rust, the way Excel's `BAHTTEXT`
does: `123456.75` becomes หนึ่งแสนสองหมื่นสามพันสี่ร้อยห้าสิบหกบาทเจ็ดสิบห้าสตางค์. Accountants check
invoices and receipts against `BAHTTEXT`, so that is the reference for every rule.

It works on exact decimals. Pass a `laravel::numeric::Decimal` straight from a money column, an
integer, or decimal text; a float is only read through its decimal text.

```rust
use baht_text::Amount;

assert_eq!(baht_text::baht_text(1_000_001), "หนึ่งล้านหนึ่งบาทถ้วน");
assert_eq!("0.50".parse::<Amount>()?.baht_text(), "ห้าสิบสตางค์");
assert_eq!("123.45".parse::<Amount>()?.number_text(), "หนึ่งร้อยยี่สิบสามจุดสี่ห้า");
# Ok::<(), baht_text::Error>(())
```

It grew out of the PHP
[baht_text gist](https://gist.github.com/phattarachai/b3ca8bee99983fe05945de63de89dff1).
Differences from it:

- ล้าน follows every group of six digits, as in `BAHTTEXT`: 1.5 × 10^12 is หนึ่งล้านห้าแสนล้าน, where
  the gist writes หนึ่งล้านล้านห้าแสนล้าน.
- An amount under one baht has no baht part: `0.50` is ห้าสิบสตางค์, not ศูนย์บาทห้าสิบสตางค์.
- Satang that round up to a whole baht carry into the baht: `0.999` is หนึ่งบาทถ้วน, where the gist
  writes ศูนย์บาทถ้วน.
- Negative amounts start with ลบ. The gist drops the sign and garbles the digits: it writes
  `-1234.5` as หนึ่งพันสองร้อยสามสิบห้าบาทห้าสิบสตางค์.
- Amounts are exact decimals, so there is no float drift and amounts of any size work. The gist
  loses digits past 2^53: it writes `u64::MAX` ending in หกร้อยสิบหก instead of หกร้อยสิบห้า.
- `number_text()` never adds บาท. The gist's `include_unit: false` still writes บาท for amounts of
  a million or more.
- Text that isn't a number is an `Error`, where the gist returns `null`.
