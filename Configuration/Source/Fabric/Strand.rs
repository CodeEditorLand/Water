//! # Fabric::Strand: every legal path between two ports
//!
//! ## What this is
//!
//! Depth-first enumeration of every simple path `From → ... → To` over the
//! Fabric's wires, bounded by `MaxDepth` and ranked by path length (cost is an
//! annotation, never a deletion).
//!
//! ## What it refuses
//!
//! - Cycles: a port already on the path is skipped; no infinite recursion.
//! - Depth over `MaxDepth`: the branch stops.

/// Enumerates legal paths from `From` to `To`, shortest first.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	From:&str,

	To:&str,

	MaxDepth:usize,
) -> Vec<Vec<String>> {
	let mut Out:Vec<Vec<String>> = Vec::new();

	let mut Path = vec![From.to_string()];

	Walk(Fabric, From, To, MaxDepth, &mut Path, &mut Out);

	Out.sort_by_key(|Item| Item.len());

	Out
}

fn Walk(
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

	for Wire in Fabric.Wires.iter().filter(|Item| Item.From.as_str() == Current)
	{
		if Path.iter().any(|Seen| Seen == &Wire.To) {
			continue;
		}

		Path.push(Wire.To.clone());

		if Wire.To == To {
			Out.push(Path.clone());
		} else {
			Walk(Fabric, &Wire.To, To, Remaining - 1, Path, Out);
		}

		Path.pop();
	}
}
