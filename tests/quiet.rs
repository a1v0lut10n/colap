// SPDX-License-Identifier: Apache-2.0
//! The parser is quiet in a consumer's debug build
//! (`docs/tasks/2026-11/2026-11-01-quiet-parser-in-debug-builds.md`).
//!
//! The parser rustemo generated had a parse trace compiled in under
//! `debug_assertions`, and before rustemo 0.8 a library caller's own
//! test run drowned in it. The parser grammr generates has no trace;
//! this holds it to that. This test binary is a debug build: it
//! re-executes itself to run one parse in a child process and reads
//! what the child wrote to stderr.

use std::path::Path;
use std::process::Command;

/// The parse under observation. Ignored, so it runs only when the
/// test below asks the harness for it by name.
#[test]
#[ignore]
fn probe_parse() {
    let report = colap::check_file(Path::new("tests/data/test_minimal.md"));
    assert!(report.is_clean(), "{:?}", report.diagnostics());
}

#[test]
fn a_library_caller_in_a_debug_build_hears_nothing() {
    let exe = std::env::current_exe().expect("the test binary knows its path");
    let out = Command::new(exe)
        .args(["--exact", "probe_parse", "--ignored", "--nocapture"])
        .output()
        .expect("the probe runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(stderr.is_empty(), "the parser wrote to stderr:\n{stderr}");
}
