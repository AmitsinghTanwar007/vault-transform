//! Builds [`ProxyTransformation`]s for the **Hyperswitch vault proxy**.
//!
//! One crate per proxy (see the workspace README): this crate owns the recipe
//! the Hyperswitch vault proxy understands and nothing about any other proxy,
//! so it compiles independently and in parallel with its siblings.
//!
//! The recipe mirrors what a connector such as Fiserv CommerceHub needs for a
//! vault card: encrypt the card block, serialize the body as JSON, then sign
//! selected headers and the body into one header. The connector only holds
//! placeholders (`{{$card_number}}`), so the proxy runs these steps after it
//! substitutes the real card data.

use hyperswitch_masking::Secret;
use vault_transform_proto::{
    proxy_message_part::Part, proxy_transform_instruction::Instruction, Body, EncryptStep,
    ProxyEncoding, ProxyEncryptScheme, ProxyMessagePart, ProxySerializeFormat, ProxySignScheme,
    ProxyTransformInstruction, ProxyTransformation, SerializeStep, SignStep,
};

/// A part of the message the proxy signs, concatenated in order.
#[derive(Debug, Clone)]
pub enum MessagePart {
    /// Value of the named request header.
    Header(String),
    /// The serialized body bytes.
    Body,
}

/// Builds the Hyperswitch vault proxy's standard "encrypt one field, serialize
/// JSON, HMAC-sign" transformation. This is the shape Fiserv CommerceHub uses;
/// a connector with the same needs reuses it instead of hand-assembling steps.
///
/// - `field` is a JSON Pointer to the block to encrypt (e.g.
///   `/source/encryptionData/encryptionBlock`).
/// - `public_key` is a base64 DER SubjectPublicKeyInfo key; the proxy
///   RSA-OAEP-SHA256 encrypts the block with it and base64-encodes the result.
/// - `message` names the header values and body the proxy HMAC-SHA256 signs,
///   writing the base64 signature to `sign_header` (which must not already be
///   present).
pub fn encrypt_serialize_sign(
    field: impl Into<String>,
    public_key: Secret<String>,
    message: Vec<MessagePart>,
    sign_key: Secret<String>,
    sign_header: impl Into<String>,
) -> ProxyTransformation {
    ProxyTransformation {
        steps: vec![
            instruction(Instruction::Encrypt(EncryptStep {
                field: field.into(),
                scheme: ProxyEncryptScheme::RsaOaepSha256 as i32,
                key: Some(public_key),
                encoding: ProxyEncoding::Base64 as i32,
            })),
            instruction(Instruction::Serialize(SerializeStep {
                format: ProxySerializeFormat::Json as i32,
            })),
            instruction(Instruction::Sign(SignStep {
                message: message.into_iter().map(message_part).collect(),
                scheme: ProxySignScheme::HmacSha256 as i32,
                key: Some(sign_key),
                encoding: ProxyEncoding::Base64 as i32,
                header: sign_header.into(),
            })),
        ],
    }
}

fn instruction(instruction: Instruction) -> ProxyTransformInstruction {
    ProxyTransformInstruction {
        instruction: Some(instruction),
    }
}

fn message_part(part: MessagePart) -> ProxyMessagePart {
    ProxyMessagePart {
        part: Some(match part {
            MessagePart::Header(name) => Part::Header(name),
            MessagePart::Body => Part::Body(Body {}),
        }),
    }
}
