---
title: Testing
weight: 5
---

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --all-targets --no-default-features
cargo test --doc --all-features
```

The README and these guides are compiled and run as doctests through `build.rs`.

The table of amounts and their expected text lives in `tests/baht_text.rs`. The PHP gist has no
tests, so the table is written from `BAHTTEXT`'s rules rather than ported.
