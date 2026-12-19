//! # Layer::Chain: order the chain and trace the onion
//!
//! ## What this is
//!
//! Orders layers by ascending `Precedence` (refusing equal precedence) and
//! produces the onion trace: `enter` for each layer outermost-first, then
//! `provider`, then `exit` in reverse.
//!
//! ## What it refuses
//!
//! - Two layers with the same precedence: `Precedence_Collision`.

/// Orders layers by precedence, refusing collisions.
pub fn Fn(
	Layers:&[crate::Layer::Struct],
) -> Result<Vec<crate::Layer::Struct>, String> {
	let mut Sorted = Layers.to_vec();

	Sorted.sort_by_key(|Item| Item.Precedence);

	for Pair in Sorted.windows(2) {
		if Pair[0].Precedence == Pair[1].Precedence {
			return Err("Precedence_Collision".into());
		}
	}

	Ok(Sorted)
}

/// Produces the onion trace for the chain.
pub fn Trace(Layers:&[crate::Layer::Struct]) -> Result<Vec<String>, String> {
	let Sorted = Fn(Layers)?;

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
