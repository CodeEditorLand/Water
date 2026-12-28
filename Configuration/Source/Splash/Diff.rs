//! # LibraryWater::Splash::Diff: the gap
//!
//! ## Contract
//!
//! - `Fn(Declared:&[String], Observed:&[String], Tested:&[String],
//!   Implemented:&[String]) -> Vec<crate::Gap::Struct>`: unions all four inputs
//!   into a sorted set of port ids and emits one `Gap` row for each port that
//!   is absent from `Implemented` and present in at least one of `Declared`,
//!   `Observed`, or `Tested`; each row records the four membership flags and
//!   `Class` `mechanical` for `Node/*` or `ExtHostRPC/*`, otherwise `semantic`.
//! - Refuses nothing: total, reports rows only (mechanism: `Vec` return).
//!
//! ## Limits
//!
//! - Classifies by hardcoded prefixes, not by `Promoter` rules.
//! - Returns rows sorted lexicographically by port id and does not emit rows
//!   for ports present only in `Implemented`.

/// Computes the gap rows.
pub fn Fn(
	Declared:&[String],

	Observed:&[String],

	Tested:&[String],

	Implemented:&[String],
) -> Vec<crate::Gap::Struct> {

	let mut Port:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Item in Declared.iter().chain(Observed).chain(Tested).chain(Implemented)

	{
		Port.insert(Item.clone());
	}

	let mut Out:Vec<crate::Gap::Struct> = Vec::new();

	for Port in Port {
		let HasDeclared = Declared.iter().any(|Item| Item == &Port);

		let HasObserved = Observed.iter().any(|Item| Item == &Port);

		let HasTested = Tested.iter().any(|Item| Item == &Port);

		let HasImplemented = Implemented.iter().any(|Item| Item == &Port);

		if !HasImplemented && (HasDeclared || HasObserved || HasTested) {
			let Class = if Port.starts_with("Node/")

				|| Port.starts_with("ExtHostRPC/")

			{
				"mechanical"
			} else {
				"semantic"
			};

			Out.push(crate::Gap::Struct {
				Class:Class.into(),
				Declared:HasDeclared,
				Implemented:HasImplemented,
				Observed:HasObserved,
				Port,
				Tested:HasTested,
			});
		}
	}

	Out
}
