//! # Parity::Parity::Fn::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Parity::Parity::Fn`; the parent router contract applies.

/// Runs the parity pass, writes `<WaterDir>/Parity.json`,
/// `<WaterDir>/Replay.json` and the receipt, and returns the written parity
/// JSON value.
///
/// # Errors
///
/// Returns `Schema_Missing`, `Dictionary_Missing`, `Events_Missing`,
/// `Reverse_Missing`, `Reverse_Stub_Invalid` or `Reverse_Stub_Missing`, a
/// path-prefixed parse error for malformed input JSON, a path-prefixed error
/// for an event row without a non-empty string `Port`, and the write error
/// when either output cannot be written.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let SchemaPath = WaterDir.join("Schema.json");

	if !SchemaPath.is_file() {
		return Err(format!("Schema_Missing: {}", SchemaPath.display()));
	}

	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	// Schema callable methods union distinct dictionary surfaces are declared
	// parity surfaces. Dictionary surfaces whose final `/` segment names a
	// schema callable method are aliases of that method, not separate declared
	// surfaces. Interface fields are registry slots, excluded from declared
	// and counted separately.
	let Schema = Core::Surface::Schema::Callable::Fn(&Model);

	let Aliases = Core::Surface::Dictionary::Aliases::Fn(&Model, &Dictionary);

	let Dictionary_Distinct:BBTreeSet<String> = Dictionary
		.iter()
		.filter(|Name| !Aliases.contains(*Name))
		.cloned()
		.collect();

	let Declared =
		Core::Surface::Union::Union::Fn(&Schema, &Dictionary_Distinct);

	let Fields:BBTreeSet<String> = Core::Surface::Schema::Fields::Fn(&Model)
		.difference(&Declared)
		.cloned()
		.collect();

	let Allowed = Core::Surface::Union::Union_Declared::Fn(&Model, &Dictionary);

	Load_Stubs::Fn(WaterDir, &Model, &Allowed)?;

	let EventsPath = Core::Input::Events::Events::Fn(WaterDir)?;

	let Shape_Of = Coverage::Coverage::Port::Shape_Of_Method::Fn(WaterDir);

	let Proxy_Order = Coverage::Coverage::Port::Proxy_Order_Of::Fn(WaterDir);

	let Events = Load_Events::Fn(
		&EventsPath,

		&Shape_Of,

		&Proxy_Order,

		&Schema,

		&Dictionary,
	)?;

	let Observed:BBTreeSet<String> = Events.keys().cloned().collect();

	let Unexercised:BBTreeSet<String> = Declared
		.iter()
		.filter(|Item| !Observed.contains(*Item))
		.cloned()
		.collect();

	let mut Match:BBTreeSet<String> = BBTreeSet::new();

	let mut Expected:BBTreeSet<String> = BBTreeSet::new();

	let mut Mismatch:BBTreeSet<String> = BBTreeSet::new();

	for Surface in Observed.iter() {
		let Records =
			Events.get(Surface).map(|Items| Items.as_slice()).unwrap_or(&[]);

		match Classify::Fn_For::Fn(Surface, Records) {
			Classification::Enum::Match => {
				Match.insert(Surface.clone());
			},

			Classification::Enum::Expected => {
				Expected.insert(Surface.clone());
			},

			Classification::Enum::Mismatch => {
				Mismatch.insert(Surface.clone());
			},
		}
	}

	let Replay = Replay::Fn::Fn(WaterDir, &Events)?;

	Hosted::JSON::Write::Fn(&WaterDir.join(Replay_File::Const), &Replay)?;

	Shortcuts::Fn(WaterDir, &Events)?;

	let Counts = json!({
		"aliases": Aliases.len(),
		"declared": Declared.len(),
		"expected": Expected.len(),
		"fields": Fields.len(),
		"match": Match.len(),
		"mismatch": Mismatch.len(),
		"observed": Observed.len(),
		"unexercised": Unexercised.len(),
	});

	// No independent upstream-vs-candidate comparison is performed here: the
	// recorded rows are checked against each other and replay round-trips
	// samples generated from the same events, so behavioural parity stays
	// unproven until an independent comparison exists.
	let Comparison = Hosted::Comparison::Pair(
		Contract::Reference::Const,

		Contract::Candidate::Const,

		false,

		false,
	);

	let mut Value = json!({
		"aliases": Aliases.iter().collect::<Vec<&String>>(),
		"counts": Counts.clone(),
		"expected": Expected.iter().collect::<Vec<&String>>(),
		"match": Match.iter().collect::<Vec<&String>>(),
		"mismatch": Mismatch.iter().collect::<Vec<&String>>(),
		"unexercised": Unexercised.iter().collect::<Vec<&String>>(),
	});

	Merge::Fn(&mut Value, &Comparison);

	Hosted::JSON::Write::Fn(&WaterDir.join("Parity.json"), &Value)?;

	let mut Receipt = json!({
		"counts": Counts,
		"digests": Digests_Of::Fn(WaterDir, &EventsPath)?,
	});

	Merge::Fn(&mut Receipt, &Comparison);

	Hosted::JSON::Write::Fn(
		&WaterDir.join(Contract::Receipt::Const),

		&Receipt,
	)?;

	Differential::Fn::Fn(WaterDir, &Counts)?;

	UI::Fn::Fn(WaterDir)?;

	CrossProcess::Fn(WaterDir)?;

	Ok(Value)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Parity::{
	Classification,
	Classify,
	Contract,
	Contract::Replay as Replay_File,
	CrossProcess,
	Differential,
	Replay,
	Shortcuts,
	UI,
};

use super::{Digests_Of, Load_Events, Load_Stubs, Merge};
