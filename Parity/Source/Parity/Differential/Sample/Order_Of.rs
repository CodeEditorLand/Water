//! # Parity::Parity::Differential::Sample::Order_Of: Order Of
//!
//! ## Contract
//!
//! - Leaf `Order_Of` of `Parity::Parity::Differential::Sample`; the parent
//!   router contract applies.

/// Deterministic sample of call indices for one seed (Fisher-Yates prefix).
pub(in crate::Parity::Comparison::Differential) fn Fn(
	Length:usize,

	Seed:u64,
) -> Vec<usize> {

	if Length == 0 {
		return Vec::new();
	}

	let mut State = if Seed == 0 { 1 } else { Seed };

	let mut Indices:Vec<usize> = (0..Length).collect();

	for Index in (1..Length).rev() {
		let Bound = (Index as u64) + 1;

		Indices.swap(Index, (super::Next::Fn(&mut State) % Bound) as usize);
	}

	Indices.truncate(Sample_Size.min(Length));

	Indices
}

use crate::Parity::Comparison::Differential::Contract::Sample::Const as Sample_Size;
