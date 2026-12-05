---
title: Installation and setup
weight: 2
---

Requires Rust 1.99+ and `laravel-rust` 0.2 or later.

```sh
cargo add baht-text-laravel-rust
```

The library is imported as `baht_text`. Register the provider for the view filter:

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

There is nothing to configure.

Features:

- `minijinja` (default): the `baht_text` view filter and the provider that registers it. It turns
  on the framework's own `minijinja` feature.

`baht_text()`, `number_text()` and `Amount` don't need the provider:

```rust
use laravel::numeric::Decimal;

let total: Decimal = "1234.50".parse()?;

assert_eq!(baht_text::baht_text(&total), "หนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์");
# Ok::<(), Box<dyn std::error::Error>>(())
```
