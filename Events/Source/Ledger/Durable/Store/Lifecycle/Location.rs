//! # Events::Ledger::Durable::Store::Lifecycle::Location: journal path
//!
//! ## Contract
//!
//! - `Struct::Location(&self) -> &FSPath`: the journal path this store owns.
//!
//! ## Limits
//!
//! - Returns the stored path verbatim.

impl Struct {

	/// The journal path this store owns.
	pub fn Location(&self) -> &FSPath { &self.Path }
}

use std::path::Path as FSPath;

use crate::Ledger::Durable::Store::Struct;
