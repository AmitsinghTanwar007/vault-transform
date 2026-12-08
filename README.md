# vault-transform

The shared vocabulary for **vault-proxy transformations** — the ordered steps
the Hyperswitch vault proxy runs on a request body *after* it substitutes real
vault data (card number, CVC, expiry) into placeholders such as
`{{$card_number}}`.

## Why this repo exists

A connector that uses a vault only holds placeholders, not the real card data,
so it cannot encrypt or sign the request itself. Instead it **declares** what
needs to happen — encrypt this field, serialize as JSON, sign these headers and
the body — and the vault proxy runs those steps once it has substituted the
real values.

Today (see connector-service PR #2991) those steps are described by a Rust type
that is written out **twice** — once on the producer side (`common_utils`) and
once on the executor side (`injector`) — with a hand-written function mapping
one onto the other, because the producer crate cannot depend on the executor
crate. Two hand-maintained copies of the same vocabulary drift.

This repo makes a single **proto** the source of truth for that vocabulary. Each
side generates its types from the same `.proto`, so the mapping disappears and
the two can no longer diverge. It is language-neutral, so a future injector,
client, or service in another language gets the same types for free.

## Layout — one crate per proxy

```
vault-transform/
├── proto/
│   └── vault_transform.proto          # the single source of truth (SSOT)
└── crates/
    ├── vault-transform-proto/         # generated types; the only shared dep
    ├── hyperswitch-vault-proxy/       # builds transformations for the HS vault proxy
    └── vgs-proxy/                     # builds transformations for VGS (stub for now)
```

**Why a crate per proxy.** In UCS all connector transformations live in one
crate, so touching one connector recompiles the whole crate. Proxies take the
opposite shape on purpose: each proxy is its own crate depending only on
`vault-transform-proto`, so the proxies build **in parallel** and editing one
never rebuilds the others. Adding a proxy is adding a sibling crate — the shared
vocabulary in `vault-transform-proto` does not change.

Each per-proxy crate **builds** (produces) the `ProxyTransformation` for that
proxy. Executing the steps (the crypto) is the proxy/injector's job and is not
in this repo yet.

## The vocabulary

A `ProxyTransformation` is an ordered list of steps. The executor runs them in a
fixed order:

1. zero or more **Encrypt** — encrypt the string at a JSON Pointer with a public
   key (RSA-OAEP-SHA256), replace it with the encoded ciphertext;
2. exactly one **Serialize** — fix the body bytes (JSON) that signing will cover;
3. zero or more **Sign** — HMAC-SHA256 over named headers + body, written to a
   target header.

Schemes/encodings are **closed enums** (`RSA_OAEP_SHA256`, `HMAC_SHA256`, `JSON`,
`BASE64`): a new one is added to the proto, never invented per connector.

### Secrets

`key` fields are declared as `SecretString` in the proto and mapped onto
`hyperswitch_masking::Secret<String>` at codegen time (`extern_path` in
`crates/vault-transform-proto/build.rs`, the same mechanism UCS's `grpc-api-types`
uses). So a key is **never a bare `String`** in generated code — the no-leak
guarantee holds by construction, not by reviewer discipline. This needs the
masking crate's `proto_tonic` feature, which supplies
`impl prost::Message for Secret<String>`.

## Using it

```rust
use hyperswitch_masking::Secret;
use hyperswitch_vault_proxy::{encrypt_serialize_sign, MessagePart};

let transformation = encrypt_serialize_sign(
    "/source/encryptionData/encryptionBlock", // JSON Pointer to the card block
    Secret::new(public_key_b64),              // Fiserv RSA public key
    vec![
        MessagePart::Header("api-key".into()),
        MessagePart::Header("client-request-id".into()),
        MessagePart::Header("timestamp".into()),
        MessagePart::Body,
    ],
    api_secret,                               // HMAC key
    "authorization",                          // target header
);
```

What stays connector-specific (the JSON Pointer, which headers get signed, the
target header name) is passed in; the recipe shape is shared.

## Adoption path

**UCS (now).** Replace the hand-written `common_utils::request::ProxyTransformation`
and its enums with `vault-transform-proto`'s generated types. A connector returns
a `ProxyTransformation` built by the matching per-proxy crate
(`hyperswitch-vault-proxy`) from its `get_vault_proxy_transformation` hook.

**Injector / vault proxy (later).** Replace `injector::ProxyTransformation` with
the same generated types and delete `external-services`'
`to_injector_transformation` — once both sides share the type, there is nothing
to map.

**Other languages (later).** Generate bindings from `proto/vault_transform.proto`
for any client or service that needs to produce or read a transformation.

## Build

```
cargo build      # builds all proxy crates in parallel
cargo test
```

Requires `protoc` on `PATH` (`brew install protobuf`).
