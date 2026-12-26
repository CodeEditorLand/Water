//! # Emit::Write: write one emitted file after inlining its bindings
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str) -> Result<(), String>`: run
//!   `Eliminate::Stage::Emit::Write(At, Text, <Producer>)`, which inlines,
//!   formats and stamps the text by `At`'s extension and writes it only when
//!   the bytes changed.
//! - Refuses a parse failure or a write failure as `Err(String)` naming `At`.
//!
//! ## Limits
//!
//! - Does not render text or choose the path; the emitter owns both.
//! - Does not format or stamp; `Eliminate::Stage::Emit` owns both.
//!
//! Because: every file Water emits flows through the one Eliminate -> Emit
//! stage, so generated output is inlined by construction.

mod Producer;

/// Inline `Text` and write it to `At` when the bytes changed.
///
/// # Errors
///
/// Returns `Err` when the text does not parse or the write fails.
pub fn Fn(At:&Path, Text:&str) -> Result<(), String> {

	Eliminate::Stage::Emit::Write(At, Text, Producer::Const)
		.map(|_| ())
		.map_err(|Each| format!("{}: {Each}", At.display()))
}

use std::path::Path;
