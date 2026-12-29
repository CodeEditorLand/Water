//! # ResearchKeys::Keys::Contract::Report: Report
//!
//! ## Contract
//!
//! - Leaf `Report` of `ResearchKeys::Keys::Contract`; the parent router
//!   contract applies.

/// Summary of one generated Keys fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Number of sorted rows.
	pub Total:usize,

	/// Rows per `Kind`.
	pub Kinds:BTreeMap<String, usize>,

	/// Rows per `Source`.
	pub Sources:BTreeMap<String, usize>,

	/// SHA-256 of the written typed `Keys.rs` bytes.
	pub Digest:String,
}

use std::collections::BTreeMap;
