//! # LibraryExtension::Extension: the compiled extension driver
//!
//! ## Contract
//!
//! - `Text:&str`: the Rest-compiled `Extension.ts`, the extension's
//!   `extension.js` (CommonJS: sets `exports.activate` / `exports.deactivate`,
//!   no ESM exports).
//! - `_Source:&str`: `include_str!("../Extension.ts")`, kept so cargo rebuilds
//!   when the source changes.
//! - Refuses a missing or uncompilable `Extension.ts` at build time (mechanism:
//!   `Compile::Probe!`).
//!
//! ## Limits
//!
//! - The text is fixed at compile time; nothing is compiled at runtime.
//! - `_Source` is never read; only its presence forces a rebuild.

/// Tracks the extension source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Extension.ts");

/// Compiled `Extension.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Extension.ts");
