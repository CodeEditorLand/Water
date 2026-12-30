//! # CLI::Run::Compare_Tree: compare one emitted tree with the committed one
//!
//! ## Contract
//!
//! - `Fn(Name:&str, Left:&Path, Right:&Path, Diff:&mut Vec<String>) ->
//!   Result<(), String>`: pushes `changed:`/`missing:`/`extra:` rows prefixed
//!   by `Name` for every difference between `Left` and `Right`.
//!
//! ## Limits
//!
//! - Reads file bytes directly; does not report unreadable files separately.

pub(super) fn Fn(
	Name:&str,

	Left:&Path,

	Right:&Path,

	Diff:&mut Vec<String>,
) -> Result<(), String> {

	super::Collect::Fn(Left, Left, &mut |Relative, Bytes| {
		match std::fs::read(Right.join(&Relative)) {
			Ok(Other) => {
				if Other != Bytes {
					Diff.push(format!("{Name}:changed:{Relative}"));
				}
			},

			Err(_) => Diff.push(format!("{Name}:missing:{Relative}")),
		}
	})?;

	super::Collect::Fn(Right, Right, &mut |Relative, _Bytes| {
		if !Left.join(&Relative).is_file() {
			Diff.push(format!("{Name}:extra:{Relative}"));
		}
	})?;

	Ok(())
}

use std::path::Path;
