//! # Coverage::Coverage: declared/emitted/observed/gap ledger
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path, Editor:&Path) -> Result<Value, String>`: computes the
//!   coverage ledger, writes `<WaterDir>/Coverage.json` and returns the written
//!   JSON value.
//! - `MUST` define `declared` as `Core::Surface::Union::Union_Declared_All::Fn`
//!   (schema declared surfaces union every dictionary surface), `emitted` as
//!   exact `Map/Mountain.json` row fields (`candidate`/`surface`/`tile`) plus
//!   JSON keys, string values and `.rs` stems under
//!   `<WaterDir>/Generated/Water/**`, and `observed` as normalized ports from
//!   `Harness/Events.json` else `Events.json`, otherwise tile receipt `Surface`
//!   values under `Tile/`.
//! - `MUST` normalize observed ports schema-first: an exact schema symbol or
//!   final `/` segment equal to one, then the same against dictionary surfaces;
//!   unmatched ports stay verbatim in `unmatched`.
//! - `MUST` sort every set (`BBTreeSet`) and write deterministic JSON with
//!   `counts`, `declared`, `emitted`, `observed`, `unmatched`,
//!   `observedPresent`, `policySkipped`, `unobservable`, `control` and `gap`
//!   (`declared - emitted - observed`, plus `emitted - declared` and `observed
//!   - declared`).
//! - `MUST` derive the route-declared set from `Dictionary.json` surfaces,
//!   `Protocol.json` shapes (`shapeSignatures`, falling back to `shapeMethods`
//!   keys) as `ExtHostRPC/<Shape>`, schema namespace methods and exported API
//!   functions as `VSCodeAPI/<ns>/<name>` (mechanism:
//!   `Observe::Route_Declared_Of::Fn`).
//! - `MUST` write the route partition under `route`: `declared`, `observed`,
//!   `policySkipped`, `unobservable`, `control`, `gap`, `unmatched`,
//!   `policyMissing` and `counts`, where every route-declared surface is
//!   classified into exactly one of observed, policySkipped, unobservable,
//!   control or gap (`declared = observed union policySkipped union
//!   unobservable union control union gap`; a control surface is never also a
//!   gap) and `unmatched` stays verbatim (mechanism:
//!   `Observe::Route_Declared_Of::Fn`, `Route_Gap`). Bucket precedence is
//!   `observed` > `policySkipped` > `unobservable` > `gap`, with `control` kept
//!   disjoint from every other bucket, so a surface present in several evidence
//!   files is classified once.
//! - `MUST` read `<WaterDir>/Policy.json` `surfaces[].Surface` as the Policy
//!   coverage set and compute `route/policyMissing` as every route-declared
//!   surface absent from it, excluding `control` and `policySkipped`
//!   (mechanism: `Observe::Policy_Surfaces_Of::Fn`, `Policy_Missing`).
//! - `MUST` read optional `<WaterDir>/Unobservable.json` as a JSON array of
//!   `{Surface, Witness}` rows, refusing a non-array shape, a non-string or
//!   empty `Surface`, or a missing/empty `Witness`; rows whose `Surface` is
//!   route-declared join `route/unobservable` and leave `route/gap` (mechanism:
//!   `Observe::Unobservable_Of::Fn`).
//! - `Gate::Check::Fn(WaterDir:&Path) -> Result<String, String>`: hard route
//!   gate over `<WaterDir>/Coverage.json`; succeeds only when `route/gap`,
//!   `route/policyMissing` and `unmatched` are present arrays and empty,
//!   otherwise returns a detail naming the gap, policy-missing and unmatched
//!   counts and samples; a missing or non-array field is refused as
//!   `Coverage_Invalid: <path>: <pointer> is missing or not an array`
//!   (mechanism: `Result`).
//! - `Port::Normalize::Fn(Port:&str, Declared:&BBTreeSet<String>) ->
//!   Option<String>`: delegates to `Core::Surface::Name::Normalize::Fn`.
//! - `Port::Normalize_Preferred::Fn(Port, Schema, Dictionary) ->
//!   Option<String>`: delegates to
//!   `Core::Surface::Name::Normalize_Preferred::Fn`.
//! - Refuses a missing, unreadable or malformed `Schema.json`, a missing or
//!   empty `Dictionary.json` (`Dictionary_Missing`), or an Editor missing the
//!   two schema TypeScript sources (mechanism: `Result`).
//! - Refuses a missing `Map/Mountain.json` (`Map_Missing`) or a map without a
//!   `files` array (mechanism: `Result`).
//! - Refuses malformed generated JSON, events (missing `Port`) or tile receipts
//!   (missing `Surface`) with the file path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Normalization is exact-name or final-segment only; no fuzzy or
//!   case-insensitive matching.
//! - `schemaDeclared` is the schema declared set while `dictionaryDeclared`
//!   counts every dictionary surface; `declared` is their union.

pub mod Gate;

pub mod Observe;

pub mod Port;

pub mod Schema;

pub mod Support;

/// Computes the coverage ledger, writes `<WaterDir>/Coverage.json`, and
/// returns the written JSON value.
pub fn Fn(WaterDir:&Path, Editor:&Path) -> Result<Value, String> {

	let Model = Schema::Load_Schema::Fn(WaterDir, Editor)?;

	let Schema_Declared = Core::Surface::Schema::Declared::Fn(&Model);

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	let Declared =
		Core::Surface::Union::Union_Declared_All::Fn(&Model, &Dictionary);

	let Emitted = Observe::Emitted_Of::Fn(WaterDir)?;

	let Shape_Of = Port::Shape_Of_Method::Fn(WaterDir);

	let Proxy_Order = Port::Proxy_Order_Of::Fn(WaterDir);

	let Policy_Skipped = Observe::Policy_Skipped_Of::Fn(WaterDir)?;

	let Policy_Surfaces = Observe::Policy_Surfaces_Of::Fn(WaterDir)?;

	let Unobservable = Observe::Unobservable_Of::Fn(WaterDir)?;

	let Route_Declared =
		Observe::Route_Declared_Of::Fn(WaterDir, &Model, &Dictionary);

	let (Observed, Unmatched, Control, Observed_Present) =
		Observe::Observed_Of::Fn(
			WaterDir,

			&Schema_Declared,

			&Dictionary,

			&Route_Declared,

			&Shape_Of,

			&Proxy_Order,
		)?;

	// The route buckets are mutually exclusive: observed wins over
	// policySkipped and unobservable, policySkipped wins over unobservable,
	// control stays out of every other bucket, and the remainder is gap.
	// Every route-declared surface lands in exactly one bucket.
	let Route_Observed:BBTreeSet<String> = Route_Declared
		.iter()
		.filter(|Item| {
			!Control.contains(*Item)

				&& (Observed.contains(*Item)
					|| Observed
						.iter()
						.any(|Name| Item.ends_with(&format!("/{Name}"))))
		})
		.cloned()
		.collect();

	let Route_Policy:BBTreeSet<String> = Policy_Skipped
		.iter()
		.filter(|Item| {
			Route_Declared.contains(*Item)

				&& !Route_Observed.contains(*Item)

				&& !Control.contains(*Item)
		})
		.cloned()
		.collect();

	let Policy_Missing:Vec<String> = Route_Declared
		.iter()
		.filter(|Item| {
			!Policy_Surfaces.contains(*Item)

				&& !Control.contains(*Item)

				&& !Route_Policy.contains(*Item)
		})
		.cloned()
		.collect();

	let Route_Unobservable:BBTreeSet<String> = Unobservable
		.iter()
		.filter(|Item| {
			Route_Declared.contains(*Item)

				&& !Route_Observed.contains(*Item)

				&& !Route_Policy.contains(*Item)

				&& !Control.contains(*Item)
		})
		.cloned()
		.collect();

	let Route_Gap:Vec<String> = Route_Declared
		.iter()
		.filter(|Item| {
			!Route_Observed.contains(*Item)

				&& !Route_Policy.contains(*Item)

				&& !Route_Unobservable.contains(*Item)

				&& !Control.contains(*Item)
		})
		.cloned()
		.collect();

	let Schema_Observed:BBTreeSet<String> = Observed
		.iter()
		.filter(|Item| Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Dictionary_Observed:BBTreeSet<String> = Observed
		.iter()
		.filter(|Item| !Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Gap_Declared:Vec<String> = Declared
		.iter()
		.filter(|Item| !Emitted.contains(*Item) && !Observed.contains(*Item))
		.cloned()
		.collect();

	let Gap_Emitted:Vec<String> = Emitted
		.iter()
		.filter(|Item| !Declared.contains(*Item))
		.cloned()
		.collect();

	let Gap_Observed:Vec<String> = Observed
		.iter()
		.filter(|Item| !Declared.contains(*Item))
		.cloned()
		.collect();

	let Value = json!({
		"control": Control.iter().collect::<Vec<&String>>(),
		"counts": {
			"control": Control.len(),
			"declared": Declared.len(),
			"dictionaryDeclared": Dictionary.len(),
			"dictionaryObserved": Dictionary_Observed.len(),
			"emitted": Emitted.len(),
			"gap": Gap_Declared.len(),
			"observed": Observed.len(),
			"policySkipped": Policy_Skipped.len(),
			"routeDeclared": Route_Declared.len(),
			"routeGap": Route_Gap.len(),
			"routeObserved": Route_Observed.len(),
			"schemaDeclared": Schema_Declared.len(),
			"schemaObserved": Schema_Observed.len(),
			"unmatched": Unmatched.len(),
			"unobservable": Route_Unobservable.len(),
		},
		"declared": Declared.iter().collect::<Vec<&String>>(),
		"emitted": Emitted.iter().collect::<Vec<&String>>(),
		"gap": {
			"declared": Gap_Declared,
			"emitted": Gap_Emitted,
			"observed": Gap_Observed,
		},
		"observed": Observed.iter().collect::<Vec<&String>>(),
		"observedPresent": Observed_Present,
		"policySkipped": Policy_Skipped.iter().collect::<Vec<&String>>(),
		"route": {
			"control": Control.iter().collect::<Vec<&String>>(),
			"counts": {
				"control": Control.len(),
				"declared": Route_Declared.len(),
				"gap": Route_Gap.len(),
				"observed": Route_Observed.len(),
				"policyMissing": Policy_Missing.len(),
				"policySkipped": Route_Policy.len(),
				"unmatched": Unmatched.len(),
				"unobservable": Route_Unobservable.len(),
			},
			"declared": Route_Declared.iter().collect::<Vec<&String>>(),
			"gap": Route_Gap,
			"observed": Route_Observed.iter().collect::<Vec<&String>>(),
			"policyMissing": Policy_Missing,
			"policySkipped": Route_Policy.iter().collect::<Vec<&String>>(),
			"unobservable": Route_Unobservable.iter().collect::<Vec<&String>>(),
		},
		"unmatched": Unmatched.iter().collect::<Vec<&String>>(),
		"unobservable": Route_Unobservable.iter().collect::<Vec<&String>>(),
	});

	Hosted::JSON::Write::Fn(&WaterDir.join("Coverage.json"), &Value)?;

	Ok(Value)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};
