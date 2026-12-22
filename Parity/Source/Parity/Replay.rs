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
//!   `{basis:"recorded_samples_vs_generated_native_table",
//!   counts:{args,match,mismatch,expected,skipped,skipped_args, skipped_error},
//!   classes:{Class:count}, diffs:[{Args,Class,Expected,Provider,Recorded,
//!   Replayed,Surface}]}` with diffs sorted and unique. `Parity::Fn` writes
//!   this value as `<WaterDir>/Replay.json`, separate from `Parity.json`.
//! - `MUST` replay `Native` through the generated `NATIVE` handler table in
//!   `Surfaces.rs` keyed by `(Surface, Args)`: a single recorded result replays
//!   to `Ok(result)`; an ambiguous entry (conflicting results) replays to
//!   `Err("Native_Ambiguous")`; a missing entry replays to
//!   `Err("Native_Miss")`. When a `Native` surface has no generated table
//!   entries, replay falls back to the deterministic recorded-result index
//!   `(Surface, Args) -> Result` with the same single/ambiguous/missing rules.
//!   `Discard` replays to `Ok("")`. `Relay` replays to
//!   `Err("Relay:<Surface>")`. `Passthrough` and any other provider replay to
//!   `Err("Passthrough:<Surface>")`.
//! - `MUST` count rows without `Args` and recorded error rows as `skipped`, and
//!   count replayed rows as `args` = `match` + `mismatch`. `skipped_error` and
//!   `skipped_args` split `skipped` into recorded error rows and rows with an
//!   empty `Args` sample; `expected` counts mismatches whose `Class` is
//!   `Provider_Passthrough` or `Provider_Relay` (provider boundary outcomes,
//!   not model matches), and `classes` maps each diff `Class`
//!   (`Provider_Passthrough`, `Provider_Relay`, `Provider_Discard`,
//!   `Native_Mismatch`, `Native_Miss`, `Native_Ambiguous`) to its mismatch
//!   count. Mismatches are never promoted to matches.
//! - Refuses a malformed `Surfaces.rs` (mechanism: `Result` naming the path).
//!
//! ## Limits
//!
//! - The handler replay is a model of the generated `Contract::Registry`
//!   dispatch, not a Rust call into the emitted crate.
//! - Only the bounded `Args`/`Result` text samples are compared; byte sizes and
//!   durations are ignored.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use super::Record::Struct;

/// Basis string recorded in `<WaterDir>/Replay.json`: recorded samples
/// round-tripped through the generated `NATIVE` table.
pub const BASIS:&str = "recorded_samples_vs_generated_native_table";

/// One generated `Surfaces.rs` row: provider plus tile and state metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {

	/// Dispatch provider (`Native`, `Relay`, `Discard`, or `Passthrough`).
	pub Provider:String,

	/// Tile id the row routes to.
	pub Tile:String,

	/// Row state (`Generated` or `Override`).
	pub State:String,
}

/// Replays recorded calls against the generated contract handlers.
///
/// # Errors
///
/// Returns a path-prefixed parse error when `Surfaces.rs` is malformed.
pub fn Fn(
	WaterDir:&Path,

	Events:&BBTreeMap<String, Vec<Struct>>,
) -> Result<Value, String> {

	let (Providers, Native) = Surfaces_Of(WaterDir)?;

	let mut Index:BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for (Surface, Records) in Events.iter() {
		for Record in Records.iter() {
			if Record.Error
				|| Record.Args.is_empty()

				|| Record.Result.is_empty()

			{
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

	let mut Expected = 0u64;

	let mut Skipped = 0u64;

	let mut Skipped_Args = 0u64;

	let mut Skipped_Error = 0u64;

	let mut Classes:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Diffs:BBTreeSet<(String, String, String, String, String, String)> =
		BBTreeSet::new();

	for (Surface, Records) in Events.iter() {
		for Record in Records.iter() {
			if Record.Error || Record.Args.is_empty() {
				Skipped += 1;

				if Record.Error {
					Skipped_Error += 1;
				} else {
					Skipped_Args += 1;
				}

				continue;
			}

			let Provider = Providers
				.get(Surface)
				.map(|Item| Item.Provider.clone())
				.unwrap_or_else(|| "Passthrough".to_string());

			let Replayed =
				Replay_One(&Provider, Surface, &Record.Args, &Index, &Native);

			if Replayed == Ok(Record.Result.clone()) {
				Match += 1;
			} else {
				Mismatch += 1;

				let Class = Diff_Class(&Provider, &Replayed);

				if Diff_Expected(Class) {
					Expected += 1;
				}

				*Classes.entry(Class.to_string()).or_default() += 1;

				Diffs.insert((
					Surface.clone(),

					Record.Args.clone(),

					Provider.clone(),

					Record.Result.clone(),

					Replayed.unwrap_or_else(|Error| format!("Err:{Error}")),

					Class.to_string(),
				));
			}
		}
	}

	let Diff_Values:Vec<Value> = Diffs
		.into_iter()
		.map(|(Surface, Args, Provider, Recorded, Replayed, Class)| {
			let Expected = Diff_Expected(&Class);

			json!({
				"Args": Args,
				"Class": Class,
				"Expected": Expected,
				"Provider": Provider,
				"Recorded": Recorded,
				"Replayed": Replayed,
				"Surface": Surface,
			})
		})
		.collect();

	Ok(json!({
		"basis": BASIS,
		"classes": Classes,
		"counts": {
			"args": Match + Mismatch,
			"expected": Expected,
			"match": Match,
			"mismatch": Mismatch,
			"skipped": Skipped,
			"skipped_args": Skipped_Args,
			"skipped_error": Skipped_Error,
		},
		"diffs": Diff_Values,
	}))
}

/// Replays one call through the provider's contract handler.
pub fn Replay_One(
	Provider:&str,

	Surface:&str,

	Args:&str,

	Index:&BBTreeMap<(String, String), BBTreeSet<String>>,

	Native:&BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>>,
) -> Result<String, String> {

	match Provider {
		"Native" => {
			if let Some(Entries) = Native.get(Surface) {
				let Some(Results) = Entries.get(Args) else {
					return Err("Native_Miss".to_string());
				};

				if Results.len() != 1 {
					return Err("Native_Ambiguous".to_string());
				}

				return Ok(Results.iter().next().cloned().unwrap_or_default());
			}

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

/// Classifies one replay mismatch by provider outcome.
pub fn Diff_Class(
	Provider:&str,

	Replayed:&Result<String, String>,
) -> &'static str {

	match Provider {
		"Native" => {
			match Replayed {
				Err(Error) if Error == "Native_Miss" => "Native_Miss",

				Err(Error) if Error == "Native_Ambiguous" => "Native_Ambiguous",

				_ => "Native_Mismatch",
			}
		},

		"Discard" => "Provider_Discard",

		"Relay" => "Provider_Relay",

		_ => "Provider_Passthrough",
	}
}

/// Whether a replay diff `Class` is a provider-boundary outcome (not a model
/// match): `Passthrough` and `Relay` cannot replay an upstream result.
pub fn Diff_Expected(Class:&str) -> bool {

	matches!(Class, "Provider_Passthrough" | "Provider_Relay")
}

/// Reads the generated `Surfaces.rs` provider column and `NATIVE` handler
/// table, defaulting to empty maps when the generated tree is absent.
///
/// # Errors
///
/// Returns a path-prefixed error when `Surfaces.rs` does not parse.
pub fn Surfaces_Of(
	WaterDir:&Path,
) -> Result<
	(
		BBTreeMap<String, Row>,

		BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>>,
	),

	String,

> {

	let Path = WaterDir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Surfaces.rs");

	if !Path.is_file() {
		return Ok((BBTreeMap::new(), BBTreeMap::new()));
	}

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let File = syn::parse_file(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let mut Providers:BBTreeMap<String, Row> = BBTreeMap::new();

	let mut Native:BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>> =
		BBTreeMap::new();

	for Item in File.items {
		let syn::Item::Const(Const) = Item else {
			continue;
		};

		let Name = Const.ident.to_string();

		if Name != "SURFACES" && Name != "NATIVE" {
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

			let mut Tile = String::new();

			let mut State = String::new();

			let mut Args = String::new();

			let mut Result = String::new();

			for Field in Row.fields {
				let syn::Member::Named(FieldName) = Field.member else {
					continue;
				};

				let Some(Value) = String_Lit(&Field.expr) else {
					continue;
				};

				match FieldName.to_string().as_str() {
					"Surface" => Surface = Value,

					"Provider" => Provider = Value,

					"Tile" => Tile = Value,

					"State" => State = Value,

					"Args" => Args = Value,

					"Result" => Result = Value,

					_ => {},
				}
			}

			if Surface.is_empty() {
				continue;
			}

			if Name == "SURFACES" {
				Providers.insert(Surface, Row { Provider, Tile, State });
			} else if Name == "NATIVE" {
				Native
					.entry(Surface)
					.or_default()
					.entry(Args)
					.or_default()
					.insert(Result);
			}
		}
	}

	Ok((Providers, Native))
}

/// Extracts a string literal from an expression.
fn String_Lit(Expr:&syn::Expr) -> Option<String> {

	match Expr {
		syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Value), .. }) => {
			Some(Value.value())
		},

		syn::Expr::Group(Group) => String_Lit(&Group.expr),

		_ => None,
	}
}
