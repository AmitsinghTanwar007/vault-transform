//! Builds [`ProxyTransformation`]s for the **VGS proxy**.
//!
//! One crate per proxy (see the workspace README). VGS transformations are not
//! implemented yet; this crate exists to prove the per-proxy layout — it
//! depends only on `vault-transform-proto`, like every proxy crate, so it
//! compiles independently of `hyperswitch-vault-proxy`.
//!
//! Add VGS's steps here when the flow lands; the shared vocabulary already
//! lives in `vault-transform-proto`, so nothing in that crate changes.

#![allow(dead_code)]

use vault_transform_proto::ProxyTransformation;

/// Placeholder: VGS needs no transformation steps today, so it produces an
/// empty transformation. Replace with the real recipe when VGS support lands.
pub fn no_transformation() -> ProxyTransformation {
    ProxyTransformation { steps: vec![] }
}
