//! # ResearchKeys::Keys::Entry::Write: Write
//!
//! ## Contract
//!
//! - Leaf `Write` of `ResearchKeys::Keys::Entry`; the parent router contract
//!   applies.

/// Writes the typed `Keys.rs` fixture into `OutDir` and returns its report.
///
/// # Errors
///
/// Returns any ledger refusal from `Fn`, or a write error from `Hosted`.
pub fn Fn(WaterDir:&Path, OutDir:&Path) -> Result<Report, String> {
	let Rows = super::Fn::Fn(WaterDir)?;

	let Rust_Path = OutDir.join("Keys.rs");

	Hosted::File::Write::Fn(&Rust_Path, &Rust_Text::Fn(&Rows))?;

	let Bytes = Hosted::File::Bytes::Fn(&Rust_Path)?;

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	Ok(Report {
		Total:Rows.len(),

		Kinds:Counts::Fn(&Rows, |Item| Item.Kind.as_str()),

		Sources:Counts::Fn(&Rows, |Item| Item.Source.as_str()),

		Digest,
	})
}

use std::path::Path;

use crate::Keys::{
	Contract::Report::Struct as Report,
	Render::{Counts, Rust_Text},
};
