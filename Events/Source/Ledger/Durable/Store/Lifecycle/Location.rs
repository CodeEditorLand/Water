//! # Events::Ledger::Durable::Store::Lifecycle::Location: journal path
//!
//! ## Contract
//!
//! - `Struct::Location(&self) -> &FsPath`: the journal path this store owns.
//!
//! ## Limits
//!
//! - Returns the stored path verbatim.

impl Struct {
	/// The journal path this store owns.
	pub fn Location(&self) -> &FsPath { &self.Path }
}

use std::path::Path as FsPath;

use crate::Ledger::Durable::Store::Struct;
