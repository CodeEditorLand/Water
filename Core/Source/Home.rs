//! # Core::Home: the Water crate's own location
//!
//! ## Contract
//!
//! - `Root::Fn() -> &'static Path`: returns `Element/Water`, the parent of
//!   `env!("CARGO_MANIFEST_DIR")` (`Element/Water/Core`).
//! - `Target::Fn() -> PathBuf`: returns `<Root>/Target`, the shipped maps and
//!   outputs directory.
//!
//! ## Limits
//!
//! - Nothing is checked for existence; if `CARGO_MANIFEST_DIR` has no parent,
//!   `Root` falls back to `.`.

pub mod Root;

pub mod Target;
