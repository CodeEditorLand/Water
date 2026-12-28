//! # Emit::Summary::Write: write Summary.json
//!
//! ## Contract
//!
//! - `Fn(Dir, Selection, Artifacts) -> Result<(), String>`: writes
//!   `<Dir>/Summary.json` for `Selection` through `Emit::Write`.
//!
//! ## Limits
//!
//! - Returns the write refusal from `Emit::Write` naming the path.

/// Writes `<Dir>/Summary.json` for `Selection`.
///
/// # Errors
///
/// Returns the write refusal from `Emit::Write` naming the path.
pub fn Fn(
	Dir:&Path,

	Selection:&crate::Route::Selection::Struct,

	Artifacts:&[String],
) -> Result<(), String> {

	crate::Write::Fn(
		&Dir.join(super::Manifest::Const),

		&super::Source::Fn(Selection, Artifacts),
	)
}

use std::path::Path;
