//! # LibraryWater::Layer::Chain::Trace: onion trace for the chain
//!
//! ## Contract
//!
//! - `Fn(Layer:&[crate::Layer::Struct]) -> Result<Vec<String>, String>`:
//!   returns `enter:<Precedence>:<Kind>:<Handler>` for each layer in ascending
//!   precedence, then `provider`, then `exit:<Precedence>:<Kind>:<Handler>` in
//!   descending precedence.
//! - Refuses `Precedence_Collision` when `Fn::Fn` refuses the layer chain
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate `Kind`, `State`, `Handler`, or `Digest` values.

/// Produces the onion trace for the chain.
///
/// # Errors
///
/// Returns `Precedence_Collision` when `Fn` refuses the layer chain.
pub fn Fn(Layer:&[crate::Layer::Struct]) -> Result<Vec<String>, String> {

	let Sorted = super::Fn::Fn(Layer)?;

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
