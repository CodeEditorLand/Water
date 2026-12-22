//! # LibraryWater::Profile::Fold: aggregate events into profile rows
//!
//! ## Contract
//!
//! - `Fn(Events:&[crate::Event::Struct]) -> Vec<crate::Profile::Struct>`:
//!   groups events by `Port` in a `BTreeMap` (rows sorted by port id); per port
//!   `InCalls` and `OutCalls` are the event count, `InBytes` sums `ArgsBytes`,
//!   `OutBytes` sums `ResultBytes`, `Errors` counts `Error` events, and
//!   `LatencyP50` / `LatencyP95` index the sorted `DurationMS` values at `len /
//!   2` and `(len * 95 / 100).min(len - 1)`.
//! - `Digest` is the sha256 seal of
//!   `Port|InCalls|InBytes|OutCalls|OutBytes|LatencyP50|LatencyP95|Errors`.
//! - Refuses nothing: empty input folds to an empty row list (mechanism: total
//!   `Vec` return).
//!
//! ## Limits
//!
//! - Percentiles are nearest-index selections over observed durations, not
//!   interpolated; `P50` is the upper middle element for even counts.
//! - `OutCalls` equals `InCalls`; each event counts once in both directions.
//! - Does not preserve event order and does not validate port ids.

/// Folds events into one profile row per port.
pub fn Fn(Events:&[crate::Event::Struct]) -> Vec<crate::Profile::Struct> {

	let mut Groups:bbtree::unsync::BBTreeMap<
		String,

		Vec<&crate::Event::Struct>,

	> = bbtree::unsync::BBTreeMap::new();

	for Item in Events.iter() {
		Groups.entry(Item.Port.clone()).or_default().push(Item);
	}

	let mut Out:Vec<crate::Profile::Struct> = Vec::new();

	for (Port, Group) in Groups {
		let InCalls = Group.len() as u64;

		let InBytes:u64 = Group.iter().map(|Item| Item.ArgsBytes as u64).sum();

		let OutBytes:u64 =
			Group.iter().map(|Item| Item.ResultBytes as u64).sum();

		let Errors:u64 = Group.iter().filter(|Item| Item.Error).count() as u64;

		let mut Latency:Vec<u64> =
			Group.iter().map(|Item| Item.DurationMS).collect();

		Latency.sort();

		let P50 = Latency[Latency.len() / 2];

		let mut Row = crate::Profile::Struct {
			Digest:String::new(),

			Errors,

			InBytes,

			InCalls,

			LatencyP50:P50,

			LatencyP95:Latency
				[(Latency.len() * 95 / 100).min(Latency.len() - 1)],

			OutBytes,

			OutCalls:InCalls,

			Port:Port.clone(),
		};

		Row.Digest = crate::Seal::Fn(&format!(
			"{}|{}|{}|{}|{}|{}|{}|{}",

			Row.Port,

			Row.InCalls,

			Row.InBytes,

			Row.OutCalls,

			Row.OutBytes,

			Row.LatencyP50,

			Row.LatencyP95,

			Row.Errors
		));

		Out.push(Row);
	}

	Out
}
