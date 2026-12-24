//! # Emit::RPC::Source::Write_Vine: Writes Vine's generated RPC tree and returns the number of files written
//!
//! ## Contract
//!
//! - Leaf `Source::Write_Vine` of `Emit::RPC`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Row::Struct as Row;
use crate::RPC::Source::Vine_Module_Source::Fn as Vine_Module_Source;
use crate::RPC::Source::Vine_Source::Fn as Vine_Source;

/// Writes Vine's generated RPC tree and returns the number of files written.
pub fn Fn(Vine:&Path, Rows:&[Row]) -> Result<usize, String> {
	let Out = match crate::Tree::Generated::Fn(Vine, "Vine") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Vine".to_string()
			);
		},
	};

	Hosted::File::Ensure::Fn(&Out)?;

	crate::Write::Fn(&Out.join("RPC.rs"), &Vine_Source(Rows)?)?;

	crate::Write::Fn(&Out.join("Module.rs"), &Vine_Module_Source())?;

	Ok(2)
}
