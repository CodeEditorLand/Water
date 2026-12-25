//! # Harness::Harness::Output::Events::Merge: Merge
//!
//! ## Contract
//!
//! - Leaf `Merge` of `Harness::Harness::Output::Events`; the parent router
//!   contract applies.

/// Appends drained rows into the durable store, one `drain` session per
/// target, skipping rows already present in the store after `Mark` (the live
/// socket mirror). A target with no drained rows still gets an empty session
/// so the ledger records every observed target.
///
/// # Errors
///
/// Returns the store's error when `Export_After`, `Register` or `Append`
/// fails.
pub fn Fn(
	Store:&mut ::Events::Ledger::Durable::Store::Struct,

	Mark:Option<(u64, u64)>,

	Target:&[String],

	Drained:&[(String, String)],
) -> Result<(), String> {
	let mut Counts:BBTreeMap<String, usize> = BBTreeMap::new();

	for Event in Store.Export_After(Mark)? {
		let Key = Event.Row.To_JSON();

		let Entry = Counts.get(&Key).copied().unwrap_or(0);

		Counts.insert(Key, Entry + 1);
	}

	let mut Pending:BBTreeMap<String, Vec<::Events::Record::Row::Struct>> =
		BBTreeMap::new();

	for (Target, Text) in Drained {
		let Ok(Value::Array(Items)) = serde_json::from_str::<Value>(Text)
		else {
			continue;
		};

		for Item in Items {
			let Ok(Row) = ::Events::Record::Row::Struct::From_Value(&Item)
			else {
				continue;
			};

			let Key = Row.To_JSON();

			match Counts.get(&Key).copied().unwrap_or(0) {
				0 => {
					Pending.entry(Target.clone()).or_default().push(Row);
				},

				Held => {
					Counts.insert(Key, Held - 1);
				},
			}
		}
	}

	let mut Ordered:Vec<String> =
		Target.iter().map(|Target| Target.trim().to_string()).collect();

	for (Target, _) in Pending.iter() {
		if !Ordered.iter().any(|Known| Known == Target) {
			Ordered.push(Target.clone());
		}
	}

	for Target in Ordered {
		if Target.is_empty() {
			continue;
		}

		let Meta = ::Events::Ledger::Durable::Meta::Struct {
			Parser:"drain".to_string(),

			Path:Target.clone(),

			Revision:"1".to_string(),
		};

		let Session = Store.Register(&Meta)?;

		if let Some(Rows) = Pending.get(&Target) {
			if !Rows.is_empty() {
				Store.Append(Session, Rows)?;
			}
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
