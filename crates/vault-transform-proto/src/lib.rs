//! Shared vault-proxy transformation vocabulary.
//!
//! The types in this crate are generated from `proto/vault_transform.proto`,
//! the single source of truth for the steps the Hyperswitch vault proxy runs on
//! a request body after substituting real vault data into placeholders. A
//! per-proxy crate (e.g. `hyperswitch-vault-proxy`, `vgs-proxy`) depends on this
//! crate and produces a [`ProxyTransformation`]; the proxy consumes it.
//!
//! `key` fields are generated as [`hyperswitch_masking::Secret<String>`], so
//! cryptographic material is never a bare `String` (see the crate's `build.rs`).

// The generated code: message/enum names follow the proto, converted to Rust
// casing by prost.
include!(concat!(env!("OUT_DIR"), "/hyperswitch.vault_transform.v1.rs"));
