# Changelog

All notable changes to `baht-text-laravel-rust` are documented in this file.

## 0.1.0 - 2026-12-05

- `baht_text()`, which writes an amount of baht in Thai words as Excel's `BAHTTEXT` does, with
  satang rounded half away from zero.
- `number_text()`, which writes a plain number with no unit and reads the digits after จุด one by
  one.
- `Amount`, an exact decimal built from a `laravel::numeric::Decimal`, any integer, decimal text,
  or a float through its decimal text.
- The `baht_text` MiniJinja filter.
