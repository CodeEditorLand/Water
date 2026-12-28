//! # Harness::Harness::Stage::Synthetic::Prepared: what the synthetic stage made
//!
//! ## Contract
//!
//! - `Struct`: what the synthetic stage materialised: `Path` (directory written
//!   under the server's `extensions/` tree) and `Methods` (number of
//!   schema-derived `languages.register*Provider` call sites).
//!
//! ## Limits
//!
//! - A plain record; it does not verify the written extension.

/// What the synthetic stage materialised.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Directory written under the server's `extensions/` tree.
	pub Path:PathBuf,

	/// Number of schema-derived `languages.register*Provider` call sites.
	pub Methods:usize,
}

use std::path::PathBuf;
