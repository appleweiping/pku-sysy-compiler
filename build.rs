//! Build script: generate the LALRPOP parser from `src/sysy.lalrpop`.
//!
//! We drive LALRPOP with explicit input and output directories so the grammar
//! is found and its generated module lands in `OUT_DIR` (where `lalrpop_mod!`
//! looks), regardless of the working directory or a custom `CARGO_TARGET_DIR`.

use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let in_dir = manifest_dir.join("src");

    println!(
        "cargo:rerun-if-changed={}",
        in_dir.join("sysy.lalrpop").display()
    );

    lalrpop::Configuration::new()
        .set_in_dir(&in_dir)
        .set_out_dir(&out_dir)
        .process()
        .expect("LALRPOP failed to generate the parser");
}
