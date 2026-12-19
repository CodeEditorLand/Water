//! # Splash::Diff: the gap
//!
//! ## What this is
//!
//! Computes gap rows: a port is a gap when it is declared, observed or tested
//! and not implemented. The class is `mechanical` for `Node/*` and
//! `ExtHostRpc/*`, `semantic` otherwise.
//!
//! ## What it refuses
//!
//! - Nothing: the diff is total; it only reports rows.

/// Computes the gap rows.
pub fn Fn(
	Declared:&[String],

	Observed:&[String],

	Tested:&[String],

	Implemented:&[String],
) -> Vec<crate::Gap::Struct> {
	let mut Ports:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Item in Declared.iter().chain(Observed).chain(Tested).chain(Implemented)
	{
		Ports.insert(Item.clone());
	}

	let mut Out:Vec<crate::Gap::Struct> = Vec::new();

	for Port in Ports {
		let HasDeclared = Declared.iter().any(|Item| Item == &Port);

		let HasObserved = Observed.iter().any(|Item| Item == &Port);

		let HasTested = Tested.iter().any(|Item| Item == &Port);

		let HasImplemented = Implemented.iter().any(|Item| Item == &Port);

		if !HasImplemented && (HasDeclared || HasObserved || HasTested) {
			let Class = if Port.starts_with("Node/")
				|| Port.starts_with("ExtHostRpc/")
			{
				"mechanical"
			} else {
				"semantic"
			};

			Out.push(crate::Gap::Struct {
				Port,
				Declared:HasDeclared,
				Observed:HasObserved,
				Tested:HasTested,
				Implemented:HasImplemented,
				Class:Class.into(),
			});
		}
	}

	Out
}
