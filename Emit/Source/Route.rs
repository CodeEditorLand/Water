//! # Emit::Route: emit Mountain's product route record table
//!
//! ## Contract
//!
//! - `Read(<WaterDir>) -> Result<Selection, String>`: reads
//!   `<WaterDir>/RouteState.json` (or `<WaterDir>/Target/RouteState.json`),
//!   validates the optional `routes` section and selects only product/valid
//!   route rows (`Status = Valid` with `State = ProductTile` or
//!   `DriverCandidate`), refusing a `ProductTile` row whose status is not
//!   `Valid` as `RouteState_Invalid:route_product_invalid:<ID>`.
//! - `Selection` also records the full ledger summary counts (`Total`,
//!   `Invalid`, `Routes`, `Combinations`, `Combinations_Valid`,
//!   `Combinations_Invalid`, `Profiles`, `Overlays`, `Valid` and `Gate`) so
//!   `Emit::Summary` can emit the route summary manifest without re-reading the
//!   ledger.
//! - `MUST` preserve the invalid combination invariant reasons in sorted
//!   `Invariants` and keep every selected row sorted by `ID`.
//! - `Mountain_Source(<Selection>) -> String`: renders
//!   `Configuration/Generated/Water/Route.rs` with a `Row` struct, `ROUTES`,
//!   `INVARIANTS`, `COUNT`, `TOTAL_COUNT`, `INVALID_COUNT`, `DIGEST` and
//!   `Find(ID)`.
//! - An absent/empty `routes` section yields an empty selection so existing
//!   fixture trees without route rows emit no `Route.rs` and keep their exact
//!   file counts.
//! - Refuses a missing/malformed ledger or malformed route row as
//!   `RouteState_Missing` / `RouteState_Invalid:<reason>` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads only `RouteState.json`; `Policy.json`/`Routes.json` are not read.
//! - Does not promote or reclassify route rows; `Flow::RouteState` owns the
//!   route states and `Flow::RouteRecord` owns `Routes.json`.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

/// One selected product/valid route row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
	/// Stable row identifier.
	pub ID:String,

	/// Row kind (`Route`, `Combination`, `Profile` or `Overlay`).
	pub Kind:String,

	/// Route/preset name.
	pub Route:String,

	/// Shell dimension value.
	pub Shell:String,

	/// Workbench dimension value.
	pub Workbench:String,

	/// Extension-host dimension value.
	pub ExtensionHost:String,

	/// Transport dimension value.
	pub Transport:String,

	/// Compile flavours (comma separated).
	pub Compile:String,

	/// `Valid` status.
	pub Status:String,

	/// Route state (`ProductTile` or `DriverCandidate`).
	pub State:String,

	/// Reason or evidence.
	pub Reason:String,

	/// Evidence source.
	pub Evidence:String,
}

/// Validated route selection for the product route table.
pub struct Selection {
	/// Selected product/valid rows sorted by `ID`.
	pub Rows:Vec<Row>,

	/// Sorted unique invariant refusal reasons from invalid combinations.
	pub Invariants:Vec<String>,

	/// Total route rows present in the ledger.
	pub Total:usize,

	/// Number of invalid route rows present in the ledger.
	pub Invalid:usize,

	/// Number of `Route` rows present in the ledger.
	pub Routes:usize,

	/// Number of `Combination` rows present in the ledger.
	pub Combinations:usize,

	/// Number of valid `Combination` rows present in the ledger.
	pub Combinations_Valid:usize,

	/// Number of invalid `Combination` rows present in the ledger.
	pub Combinations_Invalid:usize,

	/// Number of `Profile` rows present in the ledger.
	pub Profiles:usize,

	/// Number of `Overlay` rows present in the ledger.
	pub Overlays:usize,

	/// Number of `Valid` rows present in the ledger.
	pub Valid:usize,

	/// Number of `Gate` rows present in the ledger.
	pub Gate:usize,
}

/// Returns an empty selection used when the ledger carries no `routes`
/// section.
fn Empty() -> Selection {
	Selection {
		Rows:Vec::new(),

		Invariants:Vec::new(),

		Total:0,

		Invalid:0,

		Routes:0,

		Combinations:0,

		Combinations_Valid:0,

		Combinations_Invalid:0,

		Profiles:0,

		Overlays:0,

		Valid:0,

		Gate:0,
	}
}

/// Resolves the R2P2 ledger path: `<WaterDir>/RouteState.json`, else
/// `<WaterDir>/Target/RouteState.json`.
pub(crate) fn Ledger_Path(WaterDir:&Path) -> Option<PathBuf> {
	let Direct = WaterDir.join("RouteState.json");

	if Direct.is_file() {
		return Some(Direct);
	}

	let Target = WaterDir.join("Target").join("RouteState.json");

	if Target.is_file() { Some(Target) } else { None }
}

/// Reads one required non-empty string field from a route row.
fn Text<'A>(Row:&'A Value, Name:&str, Prefix:&str) -> Result<&'A str, String> {
	Row.get(Name)
		.and_then(Value::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.ok_or_else(|| format!("RouteState_Invalid:{}:{}", Prefix, Name))
}

/// Reads and validates route rows from the R2P2 ledger.
///
/// # Errors
///
/// Returns `RouteState_Missing`, `RouteState_Invalid:<reason>` or
/// `Emit refused: No_Valid_Route_Rows` when the ledger/routes section is
/// missing, malformed or contains no product/valid route row.
pub fn Read(WaterDir:&Path) -> Result<Selection, String> {
	let Path = Ledger_Path(WaterDir).ok_or_else(|| {
		format!(
			"RouteState_Missing: {}",
			WaterDir.join("RouteState.json").display()
		)
	})?;

	let Text_Value = Hosted::File::Read::Fn(&Path).map_err(|Error| {
		format!("RouteState_Missing: {}: {Error}", Path.display())
	})?;

	let Value = Tabular::JSON::Parse(&Text_Value)
		.map_err(|Error| format!("RouteState_Invalid:{}", Error))?;

	let Some(Routes_Value) = Value.get("routes") else {
		return Ok(Empty());
	};

	if Routes_Value.is_null() {
		return Ok(Empty());
	}

	let Some(Routes) = Routes_Value.as_array() else {
		return Err("RouteState_Invalid:routes".into());
	};

	let mut Rows:Vec<Row> = Vec::new();

	let mut Invariants:BBTreeSet<String> = BBTreeSet::new();

	let mut Invalid = 0usize;

	let mut Routes_Count = 0usize;

	let mut Combinations = 0usize;

	let mut Combinations_Valid = 0usize;

	let mut Combinations_Invalid = 0usize;

	let mut Profiles = 0usize;

	let mut Overlays = 0usize;

	let mut Valid = 0usize;

	let mut Gate = 0usize;

	for (Index, Item) in Routes.iter().enumerate() {
		let Prefix = format!("route:{Index}");

		let ID = Text(Item, "ID", &Prefix)?;

		let Kind = Text(Item, "Kind", &Prefix)?;

		let Status = Text(Item, "Status", &Prefix)?;

		let State = Text(Item, "State", &Prefix)?;

		let Reason = Text(Item, "Reason", &Prefix)?;

		let Evidence = Text(Item, "Evidence", &Prefix)?;

		if !matches!(Kind, "Route" | "Combination" | "Profile" | "Overlay") {
			return Err(format!(
				"RouteState_Invalid:route_kind:{}:{}",
				ID, Kind
			));
		}

		if !matches!(Status, "Valid" | "Invalid" | "Gate") {
			return Err(format!(
				"RouteState_Invalid:route_status:{}:{}",
				ID, Status
			));
		}

		if !matches!(State, "ProductTile" | "Classified" | "DriverCandidate") {
			return Err(format!(
				"RouteState_Invalid:route_state:{}:{}",
				ID, State
			));
		}

		if State == "ProductTile" && Status != "Valid" {
			return Err(format!(
				"RouteState_Invalid:route_product_invalid:{}",
				ID
			));
		}

		match Kind {
			"Route" => Routes_Count += 1,

			"Combination" => Combinations += 1,

			"Profile" => Profiles += 1,

			"Overlay" => Overlays += 1,

			_ => {},
		}

		match Status {
			"Valid" => Valid += 1,

			"Gate" => Gate += 1,

			_ => {},
		}

		if Status == "Invalid" {
			Invalid += 1;

			if Kind == "Combination" {
				Combinations_Invalid += 1;

				Invariants.insert(Reason.to_string());
			}
		}

		if Kind == "Combination" && Status == "Valid" {
			Combinations_Valid += 1;
		}

		if Status == "Valid"
			&& matches!(State, "ProductTile" | "DriverCandidate")
		{
			Rows.push(Row {
				ID:ID.to_string(),
				Kind:Kind.to_string(),
				Route:Item
					.get("Route")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Shell:Item
					.get("Shell")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Workbench:Item
					.get("Workbench")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				ExtensionHost:Item
					.get("ExtensionHost")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Transport:Item
					.get("Transport")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Compile:Item
					.get("Compile")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Status:Status.to_string(),
				State:State.to_string(),
				Reason:Reason.to_string(),
				Evidence:Evidence.to_string(),
			});
		}
	}

	if !Routes.is_empty() && Rows.is_empty() {
		return Err("Emit refused: No_Valid_Route_Rows".into());
	}

	Rows.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Ok(Selection {
		Rows,
		Invariants:Invariants.into_iter().collect(),
		Total:Routes.len(),
		Invalid,
		Routes:Routes_Count,
		Combinations,
		Combinations_Valid,
		Combinations_Invalid,
		Profiles,
		Overlays,
		Valid,
		Gate,
	})
}

/// Computes the deterministic SHA-256 digest over the selected rows and
/// invariant reasons.
fn Digest(Rows:&[Row], Invariants:&[String]) -> String {
	let mut Body = String::new();

	for Row in Rows {
		Body.push_str(&format!(
			"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
			Row.ID,
			Row.Kind,
			Row.Route,
			Row.Shell,
			Row.Workbench,
			Row.ExtensionHost,
			Row.Transport,
			Row.Compile,
			Row.Status,
			Row.State,
			Row.Reason,
			Row.Evidence
		));
	}

	for Invariant in Invariants {
		Body.push_str("invariant\t");

		Body.push_str(Invariant);

		Body.push('\n');
	}

	Hosted::Digest::Bytes_Fn(Body.as_bytes())
}

/// Renders Mountain's `Configuration/Generated/Water/Route.rs`.
pub fn Mountain_Source(Selection:&Selection) -> String {
	let Row_Tokens:Vec<TokenStream> = Selection
		.Rows
		.iter()
		.map(|Row| {
			let ID = &Row.ID;

			let Kind = &Row.Kind;

			let Route = &Row.Route;

			let Shell = &Row.Shell;

			let Workbench = &Row.Workbench;

			let ExtensionHost = &Row.ExtensionHost;

			let Transport = &Row.Transport;

			let Compile = &Row.Compile;

			let Status = &Row.Status;

			let State = &Row.State;

			let Reason = &Row.Reason;

			let Evidence = &Row.Evidence;

			quote! {
				Row {
					ID: #ID,
					Kind: #Kind,
					Route: #Route,
					Shell: #Shell,
					Workbench: #Workbench,
					ExtensionHost: #ExtensionHost,
					Transport: #Transport,
					Compile: #Compile,
					Status: #Status,
					State: #State,
					Reason: #Reason,
					Evidence: #Evidence,
				}
			}
		})
		.collect();

	let Invariant_Tokens:Vec<TokenStream> = Selection
		.Invariants
		.iter()
		.map(|Invariant| quote! { #Invariant })
		.collect();

	let Count = Selection.Rows.len();

	let Total = Selection.Total;

	let Invalid = Selection.Invalid;

	let Digest = Digest(&Selection.Rows, &Selection.Invariants);

	Hosted::Code::Pretty::Fn(
		quote! {
			/// One generated route record row.
			#[allow(non_snake_case)]
			#[derive(Clone, Copy, Debug)]
			pub struct Row {
				/// Stable row identifier.
				pub ID:&'static str,

				/// Row kind (`Route`, `Combination`, `Profile` or `Overlay`).
				pub Kind:&'static str,

				/// Route/preset name.
				pub Route:&'static str,

				/// Shell dimension value.
				pub Shell:&'static str,

				/// Workbench dimension value.
				pub Workbench:&'static str,

				/// Extension-host dimension value.
				pub ExtensionHost:&'static str,

				/// Transport dimension value.
				pub Transport:&'static str,

				/// Compile flavours (comma separated).
				pub Compile:&'static str,

				/// Route status (`Valid`).
				pub Status:&'static str,

				/// Route state (`ProductTile` or `DriverCandidate`).
				pub State:&'static str,

				/// Reason or invariant evidence.
				pub Reason:&'static str,

				/// Evidence source.
				pub Evidence:&'static str,
			}

			/// The generated product route table, sorted by `ID`.
			pub const ROUTES:&[Row] = &[
				#(#Row_Tokens),*
			];

			/// Sorted unique invariant refusal reasons for invalid combinations.
			pub const INVARIANTS:&[&str] = &[
				#(#Invariant_Tokens),*
			];

			/// Number of product/valid route rows emitted.
			pub const COUNT:usize = #Count;

			/// Total route rows present in `RouteState.json`.
			pub const TOTAL_COUNT:usize = #Total;

			/// Number of invalid route rows present in `RouteState.json`.
			pub const INVALID_COUNT:usize = #Invalid;

			/// Deterministic digest of `ROUTES` and `INVARIANTS`.
			pub const DIGEST:&str = #Digest;

			/// Finds one generated route row by identifier.
			pub fn Find(ID:&str) -> Option<&'static Row> {
				ROUTES.iter().find(|Row| Row.ID == ID)
			}
		},
		"",
	)
}
