//! # Script::Attach: the expression that loads the probe addon in a target
//!
//! ## What this is
//!
//! Compiles `Attach/Attach.ts` with Rest at build time; the compiled text is
//! an IIFE that reads `globalThis.__WaterProbePath__`, loads the addon with
//! `createRequire` (or `require`) and returns `'installed'`.
//!
//! ## What it refuses
//!
//! - A missing or uncompilable source: the macro fails the build.

/// Tracks the script source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Attach/Attach.ts");

/// Compiled `Attach.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Attach/Attach.ts");
