//! # Core::Home::Target: the shipped maps and outputs directory
//!
//! ## Contract
//!
//! - `Fn() -> PathBuf`: returns `<Root>/Target`, the shipped maps and outputs
//!   directory.
//!
//! ## Limits
//!
//! - Nothing is checked for existence; it joins `Root::Fn` and `Target`.

use std::path::PathBuf;

/// The `Element/Water/Target` directory holding shipped maps and generated
/// outputs.
pub fn Fn() -> PathBuf { super::Root::Fn().join("Target") }
