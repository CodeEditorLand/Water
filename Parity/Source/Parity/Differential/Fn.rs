//! # Parity::Parity::Differential::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Parity::Parity::Differential`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};

use crate::Parity::{Expected_Flow, Replay};

use super::Case::Struct as Case;
use super::Classify::{Diff_Class, Tile_Chain};
use super::Contract::Diff_Key::Type as Diff_Key;
use super::Contract::{Sample, Seeds};
use super::Input::{Digests_Of, Load_Calls, Policy_Of};
use super::Sample::Order_Of;

/// Runs the seeded differential fuzz replay and writes the receipt.
///
/// # Errors
///
/// Returns a path-prefixed parse error when the events file, policy file,
/// generated `Surfaces.rs` or override `Surfaces.rs` is malformed, or the
/// receipt write error.
pub fn Fn(WaterDir:&Path, Parity_Counts:&Value) -> Result<Value, String> {
	let EventsPath = Core::Input::Events::Events::Fn(WaterDir)?;

	let EventsValue = Hosted::JSON::Read::Fn(&EventsPath)
		.map_err(|Error| format!("{}: {Error}", EventsPath.display()))?;

	let Calls = Load_Calls::Fn(&EventsPath, &EventsValue)?;

	let (Rows, Native) = Replay::Surfaces_Of::Fn(WaterDir)?;

	let Policy = Policy_Of::Fn(WaterDir)?;

	let mut Index:BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for Call in Calls.iter() {
		if Call.Error || Call.Args.is_empty() || Call.Result.is_empty() {
			continue;
		}

		Index
			.entry((Call.Surface.clone(), Call.Args.clone()))
			.or_default()
			.insert(Call.Result.clone());
	}

	let mut Seed_Records:Vec<Value> = Vec::new();

	let mut Cases:Vec<Case> = Vec::new();

	let mut Diffs:BBTreeMap<Diff_Key, BBTreeSet<u64>> = BBTreeMap::new();

	let mut Total_Calls = 0u64;

	let mut Total_Match = 0u64;

	let mut Total_Mismatch = 0u64;

	for Seed in Seeds::Const {
		let Order = Order_Of::Fn(Calls.len(), Seed);

		let mut Calls_This = 0u64;

		let mut Match_This = 0u64;

		let mut Mismatch_This = 0u64;

		let mut Result_This = 0u64;

		let mut Error_This = 0u64;

		let mut Chain_This = 0u64;

		let mut Seed_Cases:Vec<Case> = Vec::new();

		for Index_Of in Order {
			let Call = &Calls[Index_Of];

			Calls_This += 1;

			let Row = Rows.get(&Call.Surface);

			let Provider = Row
				.map(|Item| Item.Provider.clone())
				.unwrap_or_else(|| "Passthrough".to_string());

			let Tile = Row.map(|Item| Item.Tile.clone()).unwrap_or_default();

			let Chain = Tile_Chain::Fn(&Call.Surface, Row);

			let Replayed = Replay::Replay_One::Fn(
				&Provider,
				&Call.Surface,
				&Call.Args,
				&Index,
				&Native,
			);

			let Tile_Error = Replayed.is_err();

			let Tile_Result = match &Replayed {
				Ok(Text) => Text.clone(),

				Err(Error) => format!("Err:{Error}"),
			};

			let mut Differed = false;

			let mut Kinds:Vec<String> = Vec::new();

			// Result diff: compare the recorded result text with the
			// generated handler outcome (error text when the handler refuses).
			let Upstream_Result = Call.Result.clone();

			if match (&Replayed, Call.Error) {
				(Ok(Text), false) => Text != &Call.Result,

				(Err(Error), true) => Error != &Call.Result,

				(..) => true,
			} {
				Differed = true;

				Result_This += 1;

				Kinds.push("Result".to_string());

				Diffs
					.entry((
						"Result".to_string(),
						Call.Surface.clone(),
						Call.Args.clone(),
						Upstream_Result,
						Tile_Result.clone(),
						Chain.clone(),
						Call.Flow.clone(),
						Expected_Flow::Fn(&Call.Flow),
					))
					.or_default()
					.insert(Seed);
			}

			// Error diff: recorded error flag versus generated handler error.
			if Call.Error != Tile_Error {
				Differed = true;

				Error_This += 1;

				Kinds.push("Error".to_string());

				Diffs
					.entry((
						"Error".to_string(),
						Call.Surface.clone(),
						Call.Args.clone(),
						Call.Error.to_string(),
						Tile_Error.to_string(),
						Chain.clone(),
						Call.Flow.clone(),
						Expected_Flow::Fn(&Call.Flow),
					))
					.or_default()
					.insert(Seed);
			}

			// Chain diff: recorded stack head must name the surface and the
			// generated tile route must exist.
			let Chain_Diff = Row.is_none()
				|| Call
					.Stack
					.first()
					.map(|Item| Item != &Call.Surface)
					.unwrap_or(false);

			if Chain_Diff {
				Differed = true;

				Chain_This += 1;

				Kinds.push("Chain".to_string());

				Diffs
					.entry((
						"Chain".to_string(),
						Call.Surface.clone(),
						Call.Args.clone(),
						Call.Stack.join(">"),
						Chain.clone(),
						Chain.clone(),
						Call.Flow.clone(),
						Expected_Flow::Fn(&Call.Flow),
					))
					.or_default()
					.insert(Seed);
			}

			if Differed {
				Mismatch_This += 1;
			} else {
				Match_This += 1;
			}

			Seed_Cases.push(Case::New(
				Seed,
				Call,
				&Tile_Result,
				Tile_Error,
				&Chain,
				Kinds,
			)?);
		}

		Total_Calls += Calls_This;

		Total_Match += Match_This;

		Total_Mismatch += Mismatch_This;

		let Seed_Values:Vec<Value> =
			Seed_Cases.iter().map(|Each| Each.Value()).collect();

		Seed_Records.push(json!({
			"calls": Calls_This,
			"chain": Chain_This,
			"digest": Hosted::Digest::Bytes::Fn(
			serde_json::to_string(&Seed_Values)
				.map_err(|Error| Error.to_string())?
				.as_bytes(),
		),
			"error": Error_This,
			"match": Match_This,
			"mismatch": Mismatch_This,
			"result": Result_This,
			"seed": Seed,
		}));

		Cases.extend(Seed_Cases);
	}

	Cases.sort_by(|Left, Right| {
		(
			Left.Seed,
			&Left.Surface,
			&Left.ArgsDigest,
			&Left.UpstreamDigest,
			&Left.TileDigest,
			&Left.Digest,
		)
			.cmp(&(
				Right.Seed,
				&Right.Surface,
				&Right.ArgsDigest,
				&Right.UpstreamDigest,
				&Right.TileDigest,
				&Right.Digest,
			))
	});

	let Case_Values:Vec<Value> = Cases.iter().map(|Each| Each.Value()).collect();

	let mut Result_Diffs = 0u64;

	let mut Error_Diffs = 0u64;

	let mut Chain_Diffs = 0u64;

	let mut Expected_Diffs = 0u64;

	let mut Classes:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Diff_Values:Vec<Value> = Vec::new();

	for (Key, Seeds) in Diffs.iter() {
		let (Kind, Surface, Args, Upstream, Tile, Chain, Flow, Expected) = Key;

		match Kind.as_str() {
			"Result" => Result_Diffs += 1,

			"Error" => Error_Diffs += 1,

			"Chain" => Chain_Diffs += 1,

			_ => {},
		}

		if *Expected {
			Expected_Diffs += 1;
		}

		let Class = Diff_Class::Fn(Kind, *Expected, Rows.get(Surface));

		*Classes.entry(Class.to_string()).or_default() += 1;

		Diff_Values.push(json!({
			"Args": Args,
			"Chain": Chain,
			"Class": Class,
			"Expected": Expected,
			"Flow": Flow,
			"Kind": Kind,
			"Seeds": Seeds.iter().copied().collect::<Vec<u64>>(),
			"Surface": Surface,
			"Tile": Tile,
			"Upstream": Upstream,
		}));
	}

	let Mut_Counts = json!({
		"calls": Total_Calls,
		"cases": Case_Values.len(),
		"chain": Chain_Diffs,
		"diffs": Diff_Values.len(),
		"error": Error_Diffs,
		"events": Calls.len(),
		"expected": Expected_Diffs,
		"match": Total_Match,
		"mismatch": Total_Mismatch,
		"result": Result_Diffs,
		"seeds": Seeds::Const.len(),
	});

	let Digests = Digests_Of::Fn(WaterDir, &EventsPath, &Case_Values)?;

	let Value = json!({
		"cases": Case_Values,
		"classes": Classes,
		"counts": Mut_Counts,
		"diffs": Diff_Values,
		"digests": Digests,
		"gap": json!({
		"chains": "recorded stack head and generated tile route only; nested frames are not replayed",
		"feasible": false,
		"reason": "Water Parity has no live upstream VS Code process; the differential compares recorded upstream outcomes with the generated tile model",
		"tiles": "generated Surfaces.rs dispatch model with Override/Water/Surfaces.rs providers overlaid (not a call into the emitted Rust crate)",
		"upstream": "recorded Harness/Events.json rows (no live VS Code upstream replay)",
	}),
		"parity": Parity_Counts,
		"policy": Policy,
		"seed": json!({
		"fixed": Seeds::Const,
		"primary": Seeds::Const[0],
		"sample": Sample::Const,
	}),
		"seeds": Seed_Records,
	});

	Hosted::JSON::Write::Fn(
		&WaterDir.join("receipts").join("Differential.json"),
		&Value,
	)?;

	Ok(Value)
}
