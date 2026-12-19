//! # Script::Call: the `Runtime.callFunctionOn` function declaration
//!
//! ## What this is
//!
//! Compiles `Call/Call.ts` with Rest at build time; the compiled text is the
//! function declaration that calls the evaluated Attach function with the
//! probe path argument (`this(Probe)`).
//!
//! ## What it refuses
//!
//! - A missing or uncompilable source: the macro fails the build.

/// Tracks the script source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Call/Call.ts");

/// Compiled `Call.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Call/Call.ts");
