![Laravel Rust Crisp](banners/laravel-rust-crisp.png)

# Laravel Rust Crisp

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-crisp?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-crisp/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-crisp/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-crisp/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-crisp?style=flat-square)](LICENSE.md)

[Crisp live chat](https://crisp.chat) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-crisp](https://github.com/jeffersongoncalves/laravel-crisp). The settings live in the same `settings` rows (group `crisp`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-crisp = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_crisp::{CrispSettings, Visitor};

laravel_rust_settings::save(&CrispSettings {
    website_id: Some("0f0e0d0c-1234-5678-9abc-def012345678".into()),
    identify_users: true,
    ..CrispSettings::default()
})
.await?;

// in your layout, with the signed-in user (or None)
let visitor = Visitor { name: Some(user.name.clone()), email: Some(user.email.clone()) };
let crisp = laravel_rust_crisp::render(Some(&visitor)).await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, visitor, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `website_id` | `None` | Crisp website ID (a UUID). Anything else renders nothing. |
| `identify_users` | `false` | Send the visitor you pass to `render` (name, email) to the chat. |
| `only_when_open` | `false` | Used by the PHP app with laravel-open-hours. Not ported: the Rust crate always renders. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
