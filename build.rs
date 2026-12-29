//! Compile the lab programs with Ambyte.
#![forbid(unsafe_code)]
use std::{env, process::Command};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=blocks");
    println!("cargo:rerun-if-changed=fixtures/BumpBuffer.edict");
    println!("cargo:rerun-if-env-changed=AMBYTE");
    println!("cargo:rerun-if-env-changed=ECHO_SOURCE");
    if !Command::new("node")
        .arg("blocks/build.mjs")
        .arg(env::var("OUT_DIR")?)
        .status()?
        .success()
    {
        return Err("Ambyte compilation failed".into());
    }
    Ok(())
}
