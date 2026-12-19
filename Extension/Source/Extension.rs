//! # Extension::Extension: the compiled extension driver
//!
//! ## What this is
//!
//! Compiles `Extension.ts` with Rest at build time; the compiled text is the
//! extension's `extension.js` (CJS-compatible: no ESM exports; sets
//! `exports.activate` / `exports.deactivate`).
//!
//! ## What it refuses
//!
//! - A missing or uncompilable source: the macro fails the build.

/// Tracks the extension source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Extension.ts");

/// Compiled `Extension.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Extension.ts");
