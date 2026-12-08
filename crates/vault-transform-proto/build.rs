use std::{env, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=../../proto/vault_transform.proto");

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);

    let mut config = prost_build::Config::new();
    config.out_dir(&out_dir);

    // Map the proto `SecretString` message onto the masking wrapper, exactly as
    // grpc-api-types does in UCS. prost then generates every `key` field as
    // `Secret<String>` directly, so no code downstream ever sees a bare key —
    // the no-leak guarantee holds by construction, not by discipline.
    config.extern_path(
        ".hyperswitch.vault_transform.v1.SecretString",
        "::hyperswitch_masking::Secret<String>",
    );

    config.compile_protos(&["../../proto/vault_transform.proto"], &["../../proto"])?;

    Ok(())
}
