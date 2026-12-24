//! # ResearchKeys::Keys::Entry::Write: Write
//!
//! ## Contract
//!
//! - Leaf `Write` of `ResearchKeys::Keys::Entry`; the parent router contract applies.

/// Writes `Keys.json` and `Keys.rs` into `OutDir` and returns their report.
///
/// # Errors
///
/// Returns any ledger refusal from `Fn`, or a write error from `Hosted`.
pub fn Fn(WaterDir:&Path, OutDir:&Path) -> Result<Report, String> {
	let Rows = super::Fn::Fn(WaterDir)?;

	let Json_Path = OutDir.join("Keys.json");

	Hosted::JSON::Write::Fn(&Json_Path, &Rows)?;

	Hosted::File::Write::Fn(
		&OutDir.join("Keys.rs"),
		&Rust_Text::Fn(&Rows),
	)?;

	let Bytes = Hosted::File::Bytes::Fn(&Json_Path)?;

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	Ok(Report {
		Total:Rows.len(),

		Kinds:Counts::Fn(&Rows, |Item| Item.Kind.as_str()),

		Sources:Counts::Fn(&Rows, |Item| Item.Source.as_str()),

		Digest,
	})
}

use std::path::Path;

use crate::Keys::Contract::Report::Struct as Report;
use crate::Keys::Render::{Counts, Rust_Text};
