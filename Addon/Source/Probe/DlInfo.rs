//! # Addon::Probe::DlInfo: loaded-image path of an address
//!
//! ## Contract
//!
//! - `Fn::Fn(Anchor:*const c_void) -> String`: resolves `Anchor` to the loaded
//!   image's file path, or an empty string: `dladdr` on Unix and
//!   `GetModuleHandleExW` + `GetModuleFileNameW` on Windows.
//! - Refuses a symbol outside a loaded image or a null `dli_fname` when the
//!   lookup fails or yields no name (mechanism: fallback `String::new()` after
//!   the check).
//!
//! ## Limits
//!
//! - Converts the path lossily from C string bytes; it does not guarantee the
//!   returned path exists or is UTF-8.

pub mod Fn;

pub mod Struct;
