//! # Emit::Summary::Manifest: summary manifest name
//!
//! ## Contract
//!
//! - `Const:&str`: the manifest file name written into the resolved Water
//!   target directory (`Summary.json`).
//!
//! ## Limits
//!
//! - A literal name.

/// Manifest file name written into the resolved Water target directory.
pub const Const:&str = "Summary.json";
