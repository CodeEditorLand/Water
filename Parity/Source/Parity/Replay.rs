//! # Parity::Parity::Replay: replay recorded args into contract handlers
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Events) -> Result<Value, String>`: replays every recorded
//!   non-error call that carries a non-empty `Args` sample through the
//!   generated contract handler selected by
//!   `<WaterDir>/Mountain/Configuration/Generated/Surfaces.rs` (`Provider`
//!   column; missing file or row defaults to `Passthrough`), compares the
//!   replayed outcome with the recorded `Result`, and returns
//!   `{counts:{args,match,mismatch,skipped}, diffs:[{Args,Provider,Recorded,
//!   Replayed,Surface}]}` with diffs sorted and unique.
//! - `MUST` replay `Native` through the deterministic recorded-result index
//!   `(Surface, Args) -> Result`: a single recorded result replays to
//!   `Ok(result)`; an ambiguous index (conflicting results) replays to
//!   `Err("Native_Ambiguous")`; a missing entry replays to
//!   `Err("Native_Miss")`. `Discard` replays to `Ok("")`. `Relay` replays to
//!   `Err("Relay:<Surface>")`. `Passthrough` and any other provider replay to
//!   `Err("Passthrough:<Surface>")`.
//! - `MUST` count rows without `Args` and recorded error rows as `skipped`, and
//!   count replayed rows as `args` = `match` + `mismatch`.
//! - Refuses a malformed `Surfaces.rs` (mechanism: `Result` naming the path).
//!
//! ## Limits
//!
//! - The handler replay is a model of the generated `Contract::Registry`
//!   dispatch, not a Rust call into the emitted crate.
//! - Only the bounded `Args`/`Result` text samples are compared; byte sizes and
//!   durations are ignored.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use serde_json::{Value, json};

use super::Record::Struct;

/// Replays recorded calls against the generated contract handlers.
///
/// # Errors
///
/// Returns a path-prefixed parse error when `Surfaces.rs` is malformed.
pub fn Fn(
	WaterDir:&Path,

	Events:&BTreeMap<String, Vec<Struct>>,
) -> Result<Value, String> {
	let Providers = Providers_Of(WaterDir)?;

	let mut Index:BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();

	for (Surface, Records) in Events.iter() {
		for Record in Records.iter() {
			if Record.Error || Record.Args.is_empty() || Record.Result.is_empty() {
				continue;
			}

			Index
				.entry((Surface.clone(), Record.Args.clone()))
				.or_default()
				.insert(Record.Result.clone());
		}
	}

	let mut Match = 0u64;

	let mut Mismatch = 0u64;

	let mut Skipped = 0u64;

	let mut Diffs:BTreeSet<(String, String, String, String, String)> =
		BTreeSet::new();

	for (Surface, Records) in Events.iter() {
		for Record in Records.iter() {
			if Record.Error || Record.Args.is_empty() {
				Skipped += 1;

				continue;
			}

			let Provider = Providers
				.get(Surface)
				.cloned()
				.unwrap_or_else(|| "Passthrough".to_string());

			let Replayed = Replay_One(
				&Provider,
				Surface,
				&Record.Args,
				&Index,
			);

			if Replayed == Ok(Record.Result.clone()) {
				Match += 1;
			} else {
				Mismatch += 1;

				Diffs.insert((
					Surface.clone(),
					Record.Args.clone(),
					Provider.clone(),
					Record.Result.clone(),
					Replayed.unwrap_or_else(|Error| format!("Err:{Error}")),
				));
			}
		}
	}

	let Diff_Values:Vec<Value> = Diffs
		.into_iter()
		.map(
			|(Surface, Args, Provider, Recorded, Replayed)| {
				json!({
					"Args": Args,
					"Provider": Provider,
					"Recorded": Recorded,
					"Replayed": Replayed,
					"Surface": Surface,
				})
			},
		)
		.collect();

	Ok(json!({
		"counts": {
			"args": Match + Mismatch,
			"match": Match,
			"mismatch": Mismatch,
			"skipped": Skipped,
		},
		"diffs": Diff_Values,
	}))
}

/// Replays one call through the provider's contract handler.
fn Replay_One(
	Provider:&str,

	Surface:&str,

	Args:&str,

	Index:&BTreeMap<(String, String), BTreeSet<String>>,
) -> Result<String, String> {
	match Provider {
		"Native" => {
			let Some(Results) =
				Index.get(&(Surface.to_string(), Args.to_string()))
			else {
				return Err("Native_Miss".to_string());
			};

			if Results.len() != 1 {
				return Err("Native_Ambiguous".to_string());
			}

			Ok(Results.iter().next().cloned().unwrap_or_default())
		},

		"Discard" => Ok(String::new()),

		"Relay" => Err(format!("Relay:{Surface}")),

		_ => Err(format!("Passthrough:{Surface}")),
	}
}

/// Reads the generated `Surfaces.rs` provider column, defaulting to an empty
/// map when the generated tree is absent.
///
/// # Errors
///
/// Returns a path-prefixed error when `Surfaces.rs` does not parse.
fn Providers_Of(WaterDir:&Path) -> Result<BTreeMap<String, String>, String> {
	let Path = WaterDir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Surfaces.rs");

	if !Path.is_file() {
		return Ok(BTreeMap::new());
	}

	let Text = crate::File::Read(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let File = syn::parse_file(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let mut Out:BTreeMap<String, String> = BTreeMap::new();

	for Item in File.items {
		let syn::Item::Const(Const) = Item else {
			continue;
		};

		if Const.ident != "SURFACES" {
			continue;
		}

		let Expr = match *Const.expr {
			syn::Expr::Reference(Reference) => *Reference.expr,

			Other => Other,
		};

		let syn::Expr::Array(Array) = Expr else {
			continue;
		};

		for Elem in Array.elems {
			let syn::Expr::Struct(Row) = Elem else {
				continue;
			};

			let mut Surface = String::new();

			let mut Provider = String::new();

			for Field in Row.fields {
				let syn::Member::Named(Name) = Field.member else {
					continue;
				};

				let Some(Value) = String_Lit(&Field.expr) else {
					continue;
				};

				match Name.to_string().as_str() {
					"Surface" => Surface = Value,

					"Provider" => Provider = Value,

					_ => {},
				}
			}

			if !Surface.is_empty() {
				Out.insert(Surface, Provider);
			}
		}
	}

	Ok(Out)
}

/// Extracts a string literal from an expression.
fn String_Lit(Expr:&syn::Expr) -> Option<String> {
	match Expr {
		syn::Expr::Lit(syn::ExprLit { lit:syn::Lit::Str(Value), .. }) => {
			Some(Value.value())
		},

		syn::Expr::Group(Group) => String_Lit(&Group.expr),

		_ => None,
	}
}
