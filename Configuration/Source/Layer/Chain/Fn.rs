//! # LibraryWater::Layer::Chain::Fn: order layers by precedence
//!
//! ## Contract
//!
//! - `Fn(Layer:&[crate::Layer::Struct]) -> Result<Vec<crate::Layer::Struct>,
//!   String>`: returns the layers sorted ascending by `Precedence` (stable
//!   sort).
//! - Refuses duplicate `Precedence` with `Precedence_Collision` (mechanism:
//!   `Result` after the sorted adjacent-pair scan).
//!
//! ## Limits
//!
//! - Does not validate `Kind`, `State`, `Handler`, or `Digest` values.

/// Orders layers by ascending precedence, refusing equal precedence.
///
/// # Errors
///
/// Returns `Precedence_Collision` when two layers share a `Precedence`.
pub fn Fn(
	Layer:&[crate::Layer::Struct],
) -> Result<Vec<crate::Layer::Struct>, String> {

	let mut Sorted = Layer.to_vec();

	Sorted.sort_by_key(|Item| Item.Precedence);

	for Pair in Sorted.windows(2) {
		if Pair[0].Precedence == Pair[1].Precedence {
			return Err("Precedence_Collision".into());
		}
	}

	Ok(Sorted)
}
