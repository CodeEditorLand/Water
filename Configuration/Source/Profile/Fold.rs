//! # Profile::Fold: aggregate events into profile rows
//!
//! ## What this is
//!
//! Folds events by port: in/out calls and bytes, latency p50/p95 from the
//! sorted durations, error count and a digest over the row.
//!
//! ## What it refuses
//!
//! - Nothing: an empty event list folds to an empty row list.

/// Folds events into one profile row per port.
pub fn Fn(Events:&[crate::Event::Struct]) -> Vec<crate::Profile::Struct> {
	let mut Groups:std::collections::BTreeMap<
		String,
		Vec<&crate::Event::Struct>,
	> = std::collections::BTreeMap::new();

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

		let P95 = Latency[(Latency.len() * 95 / 100).min(Latency.len() - 1)];

		let mut Row = crate::Profile::Struct {
			Port:Port.clone(),

			InCalls,

			InBytes,

			OutCalls:InCalls,

			OutBytes,

			LatencyP50:P50,

			LatencyP95:P95,

			Errors,

			Digest:String::new(),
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
