//! # Fabric::Strand::Walk: recursive simple-path walk
//!
//! ## Contract
//!
//! - `Fn(Fabric:&crate::Fabric::Struct, Current:&str, To:&str, Remaining:usize,
//!   Path:&mut Vec<String>, Out:&mut Vec<Vec<String>>)`: appends simple paths
//!   from `Current` to `To`, consuming one hop of `Remaining`.
//! - `MUST NOT` revisit a port already on `Path` (mechanism: membership check).
//! - `MUST NOT` extend a branch past `MaxDepth` (mechanism: `Remaining == 0`
//!   early return).
//!
//! ## Limits
//!
//! - Recursive; does not deduplicate paths or validate ports.

pub(super) fn Fn(
	Fabric:&crate::Fabric::Struct,

	Current:&str,

	To:&str,

	Remaining:usize,

	Path:&mut Vec<String>,

	Out:&mut Vec<Vec<String>>,
) {

	if Remaining == 0 {
		return;
	}

	for Wire in Fabric.Wire.iter().filter(|Item| Item.From.as_str() == Current)

	{
		if Path.iter().any(|Seen| Seen == &Wire.To) {
			continue;
		}

		Path.push(Wire.To.clone());

		if Wire.To == To {
			Out.push(Path.clone());
		} else {
			Fn(Fabric, &Wire.To, To, Remaining - 1, Path, Out);
		}

		Path.pop();
	}
}
