// SPDX-License-Identifier: Apache-2.0
//! Generates the parser of cola from its grammar, with grammr.
//!
//! `src/grammar/cola.grammr` is the one grammar. The parser grammr
//! makes of it is one self-contained source file, written to `OUT_DIR`
//! and included by `src/parser/mod.rs`; nothing generated is checked
//! in, and a change to the grammar needs nothing but a build.

use std::path::PathBuf;
use std::process::exit;

fn main() {
    let grammar = "src/grammar/cola.grammr";
    println!("cargo:rerun-if-changed={grammar}");
    println!("cargo:rerun-if-changed=build.rs");
    let text = match std::fs::read_to_string(grammar) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{grammar}: {error}");
            exit(1);
        }
    };
    let parser = match grammr::generate::generate(&text) {
        Ok(parser) => parser,
        Err(error) => {
            eprintln!("{grammar}: {error}");
            exit(1);
        }
    };
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("set by cargo"));
    if let Err(error) = std::fs::write(out.join("cola.rs"), parser) {
        eprintln!("the parser of cola: {error}");
        exit(1);
    }
}
