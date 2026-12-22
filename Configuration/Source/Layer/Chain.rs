//! # LibraryWater::Layer::Chain: order the chain and trace the onion
//!
//! ## Contract
//!
//! - `Fn(Layer:&[crate::Layer::Struct]) -> Result<Vec<crate::Layer::Struct>,
//!   String>`: returns the layers sorted ascending by `Precedence` (stable
//!   sort).
//! - `Trace(Layer:&[crate::Layer::Struct]) -> Result<Vec<String>, String>`:
//!   returns `enter:<Precedence>:<Kind>:<Handler>` for each layer in ascending
//!   precedence, then `provider`, then `exit:<Precedence>:<Kind>:<Handler>` in
//!   descending precedence.
//! - Refuses duplicate `Precedence` with `Precedence_Collision` (mechanism:
//!   `Result` after the sorted adjacent-pair scan).
//!
//! ## Limits
//!
//! - Does not validate `Kind`, `State`, `Handler`, or `Digest` values.
//! - Does not deduplicate layers or renumber precedence.
//! - `Trace` propagates `Fn`'s collision refusal unchanged.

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

/// Produces the onion trace for the chain.
///
/// # Errors
///
/// Returns `Precedence_Collision` when `Fn` refuses the layer chain.
pub fn Trace(Layer:&[crate::Layer::Struct]) -> Result<Vec<String>, String> {

	let Sorted = Fn(Layer)?;

	let mut Out:Vec<String> = Vec::new();

	for Item in Sorted.iter() {
		Out.push(format!(
			"enter:{}:{}:{}",

			Item.Precedence,

			Item.Kind.Str(),

			Item.Handler
		));
	}

	Out.push("provider".into());

	for Item in Sorted.iter().rev() {
		Out.push(format!(
			"exit:{}:{}:{}",

			Item.Precedence,

			Item.Kind.Str(),

			Item.Handler
		));
	}

	Ok(Out)
}
