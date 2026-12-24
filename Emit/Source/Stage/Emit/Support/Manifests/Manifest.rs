//! # Emit::Emit::Support::Manifests::Manifest: emitted-tree manifest name
//!
//! ## Contract
//!
//! - `Const:&str`: the manifest file name recording the relative paths this
//!   generator emitted (`.Water_Emit.json`).
//!
//! ## Limits
//!
//! - A literal name; the manifest format is owned by `Manifest_Text` and
//!   `Write_Manifest`.

/// Manifest file recording the relative paths this generator emitted.
pub(crate) const Const:&str = ".Water_Emit.json";
