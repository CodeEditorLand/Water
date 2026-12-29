//! # Emit::Route::Digest: Computes the deterministic SHA-256 digest over the selected rows and invariant reasons
//!
//! ## Contract
//!
//! - Leaf `Digest` of `Emit::Route`; the parent router contract applies.

/// Computes the deterministic SHA-256 digest over the selected rows and
/// invariant reasons.
pub(crate) fn Fn(Rows:&[Row], Invariants:&[String]) -> String {
	let mut Body = String::new();

	for Row in Rows {
		let _ = write!(
			Body,
			"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
			Row.ID,
			Row.Kind,
			Row.Route,
			Row.Shell,
			Row.Workbench,
			Row.ExtensionHost,
			Row.Transport,
			Row.Compile,
			Row.Status,
			Row.State,
			Row.Reason,
			Row.Evidence
		);
	}

	for Invariant in Invariants {
		Body.push_str("invariant\t");

		Body.push_str(Invariant);

		Body.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Body.as_bytes())
}

use std::fmt::Write as _;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

use crate::Route::Row::Struct as Row;
