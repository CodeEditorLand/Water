//! # ResearchKeys::Keys: deterministic research Keys fixture generator
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<Vec<Row>, String>`: reads the existing Water
//!   ledgers `Protocol.json` (`shapeNames`, `shapeMethods`, `shapeSignatures`,
//!   `proxyOrder`), `Schema.json` (`types`, `api`, `methods`),
//!   `Dictionary.json` (`surfaces`), `Policy.json` (`surfaces`) and
//!   `Map/Mountain.json` (`files`), derives one sorted `Row` per source key and
//!   refuses missing or malformed ledgers.
//! - `Write(<WaterDir>, <OutDir>) -> Result<Report, String>`: writes sorted
//!   `Keys.json` and `Keys.rs` rows under `<OutDir>` and returns total, kind
//!   and source counts plus the SHA-256 of `Keys.json`.
//! - `MUST` sort rows deterministically through a `BTreeSet<Row>` and never
//!   read VS Code TypeScript directly (ledgers only).
//! - `MUST NOT` write product rows or touch product `Generated`, `Override` or
//!   `Source`.
//!
//! ## Limits
//!
//! - Keys are source candidates for the research driver only; no row carries
//!   observation evidence or product truth.
//! - The ledgers currently carry no proposed-API markers, so `Proposed` stays
//!   `false` until a ledger marks a key.

use std::{
	collections::{BTreeMap, BTreeSet},
	fmt::Write as _,
	path::Path,
};

use serde_json::Value;

use crate::{Ledger, Row::Row};

/// Fixed gate name for every research key row.
pub const GATE:&str = "Research/Keys";

/// Fixed provenance marker for every research key row.
pub const PROVENANCE:&str = "source-key";

/// Summary of one generated Keys fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {

	/// Number of sorted rows.
	pub Total:usize,

	/// Rows per `Kind`.
	pub Kinds:BTreeMap<String, usize>,

	/// Rows per `Source`.
	pub Sources:BTreeMap<String, usize>,

	/// SHA-256 of the written `Keys.json` bytes.
	pub Digest:String,
}

/// Derives the sorted research keys from the existing Water ledgers.
///
/// # Errors
///
/// Returns `Ledger_Missing` or `Ledger_Malformed` when any required ledger is
/// absent, unreadable, malformed or missing a required field.
pub fn Fn(WaterDir:&Path) -> Result<Vec<Row>, String> {

	let mut Rows:BTreeSet<Row> = BTreeSet::new();

	Protocol(WaterDir, &mut Rows)?;

	Schema(WaterDir, &mut Rows)?;

	Dictionary(WaterDir, &mut Rows)?;

	Policy(WaterDir, &mut Rows)?;

	Map(WaterDir, &mut Rows)?;

	Ok(Rows.into_iter().collect())
}

/// Writes `Keys.json` and `Keys.rs` into `OutDir` and returns their report.
///
/// # Errors
///
/// Returns any ledger refusal from `Fn`, or a write error from `Hosted`.
pub fn Write(WaterDir:&Path, OutDir:&Path) -> Result<Report, String> {

	let Rows = Fn(WaterDir)?;

	let Json_Path = OutDir.join("Keys.json");

	let Rust_Path = OutDir.join("Keys.rs");

	Hosted::JSON::Write(&Json_Path, &Rows)?;

	Hosted::File::Write(&Rust_Path, &Rust_Text(&Rows))?;

	let Bytes = Hosted::File::Bytes(&Json_Path)?;

	let Digest = Hosted::Digest::Bytes_Fn(&Bytes);

	Ok(Report {
		Total:Rows.len(),

		Kinds:Counts(&Rows, |Item| Item.Kind.as_str()),

		Sources:Counts(&Rows, |Item| Item.Source.as_str()),

		Digest,
	})
}

/// Reads Protocol.json shapes, methods and proxy order.
fn Protocol(WaterDir:&Path, Rows:&mut BTreeSet<Row>) -> Result<(), String> {

	const LABEL:&str = "Target/Protocol.json";

	let Doc = Ledger::Read(WaterDir, "Protocol.json")?;

	let ShapeNames = Ledger::Strings(&Doc, "shapeNames", LABEL)?;

	let ShapeMethods = Ledger::Object(&Doc, "shapeMethods", LABEL)?;

	let ShapeSignatures = Ledger::Object(&Doc, "shapeSignatures", LABEL)?;

	let ProxyOrder = Ledger::Strings(&Doc, "proxyOrder", LABEL)?;

	let Name_Set:BTreeSet<String> = ShapeNames.iter().cloned().collect();

	for Shape in ShapeMethods {
		let Items = Shape.1.as_array().ok_or_else(|| {
			format!(
				"Ledger_Malformed: {LABEL}: `shapeMethods.{}` must be an array",

				Shape.0
			)
		})?;

		for Item in Items {
			if !Item.is_string() {
				return Err(format!(
					"Ledger_Malformed: {LABEL}: `shapeMethods.{}` must contain strings",

					Shape.0
				));
			}
		}
	}

	let mut Shapes:BTreeSet<String> = Name_Set.clone();

	for Shape in ShapeMethods.keys() {
		Shapes.insert(Shape.clone());
	}

	for Shape in ShapeSignatures.keys() {
		Shapes.insert(Shape.clone());
	}

	for Shape in &Shapes {
		let Source = if Name_Set.contains(Shape) {
			"Target/Protocol.json#shapeNames"
		} else if ShapeSignatures.contains_key(Shape) {
			"Target/Protocol.json#shapeSignatures"
		} else {
			"Target/Protocol.json#shapeMethods"
		};

		Rows.insert(Row_Of("RPC/Shape", Shape, Source, Shape, "", ""));
	}

	for Proxy in &ProxyOrder {
		Rows.insert(Row_Of(
			"RPC/Proxy",

			Proxy,

			"Target/Protocol.json#proxyOrder",

			Proxy,

			"",

			"",
		));
	}

	for (Shape, Value) in ShapeSignatures {
		let Label = format!("{LABEL}: shapeSignatures.{Shape}");

		let Methods = Ledger::Object(Value, "methods", &Label)?;

		for (Method_Key, Method_Value) in Methods {
			let Method_Label = format!("{Label}.methods.{Method_Key}");

			let Channel = Ledger::Text(Method_Value, "channel", &Method_Label)?;

			let Method = Ledger::Text(Method_Value, "method", &Method_Label)?;

			let _ = Channel;

			let Event = Ledger::Bool(Method_Value, "event", &Method_Label)?;

			let Register =
				Ledger::Bool(Method_Value, "register", &Method_Label)?;

			let Signature =
				Method_Signature(Method_Value, &Method, &Method_Label)?;

			let Kind = if Register {
				"RPC/Register"
			} else if Event {
				"RPC/Event"
			} else {
				"RPC/Method"
			};

			Rows.insert(Row_Of(
				Kind,

				&Method,

				"Target/Protocol.json#shapeSignatures",

				Shape,

				&Method,

				&Signature,
			));
		}
	}

	Ok(())
}

/// Reads Schema.json types, API functions and provider methods.
fn Schema(WaterDir:&Path, Rows:&mut BTreeSet<Row>) -> Result<(), String> {

	const LABEL:&str = "Target/Schema.json";

	let Doc = Ledger::Read(WaterDir, "Schema.json")?;

	let Types = Ledger::Object(&Doc, "types", LABEL)?;

	let API = Ledger::Array(&Doc, "api", LABEL)?;

	let Methods = Ledger::Array(&Doc, "methods", LABEL)?;

	for (Family, Value) in Types {
		let Label = format!("{LABEL}: types.{Family}");

		let Items = Value.as_array().ok_or_else(|| {
			format!("Ledger_Malformed: {Label}: must be an array")
		})?;

		for Item in Items {
			let Name = Item.as_str().ok_or_else(|| {
				format!("Ledger_Malformed: {Label}: must contain strings")
			})?;

			Rows.insert(Row_Of(
				"API/Type",

				Name,

				&format!("Target/Schema.json#types.{Family}"),

				"",

				"",

				"",
			));
		}
	}

	for (Index, Item) in API.iter().enumerate() {
		let Label = format!("{LABEL}: api[{Index}]");

		let Namespace = Ledger::Text(Item, "namespace", &Label)?;

		let Name = Ledger::Text(Item, "name", &Label)?;

		let Returns = Ledger::Text(Item, "returns", &Label)?;

		let Signature = API_Signature(Item, &Name, &Returns, &Label)?;

		let Key = format!("{Namespace}.{Name}");

		Rows.insert(Row_Of(
			"API/Function",

			&Key,

			"Target/Schema.json#api",

			&Namespace,

			&Name,

			&Signature,
		));
	}

	for (Index, Item) in Methods.iter().enumerate() {
		let Label = format!("{LABEL}: methods[{Index}]");

		let Namespace = Ledger::Text(Item, "namespace", &Label)?;

		let Name = Ledger::Text(Item, "name", &Label)?;

		let Signature = Ledger::Text(Item, "signature", &Label)?;

		let _ = Ledger::Array(Item, "targets", &Label)?;

		let Key = format!("{Namespace}.{Name}");

		let Kind = if Name.ends_with("Provider") {
			"API/Provider"
		} else {
			"API/Method"
		};

		Rows.insert(Row_Of(
			Kind,

			&Key,

			"Target/Schema.json#methods",

			&Namespace,

			&Name,

			&Signature,
		));
	}

	Ok(())
}

/// Reads Dictionary.json exact surfaces.
fn Dictionary(WaterDir:&Path, Rows:&mut BTreeSet<Row>) -> Result<(), String> {

	const LABEL:&str = "Target/Dictionary.json";

	let Doc = Ledger::Read(WaterDir, "Dictionary.json")?;

	let Surfaces = Ledger::Strings(&Doc, "surfaces", LABEL)?;

	if Surfaces.is_empty() {
		return Err(format!("Ledger_Malformed: {LABEL}: `surfaces` is empty"));
	}

	for Surface in Surfaces {
		if Surface.is_empty() {
			return Err(format!(
				"Ledger_Malformed: {LABEL}: `surfaces` contains an empty name"
			));
		}

		Rows.insert(Row_Of(
			"Dictionary/Surface",

			&Surface,

			"Target/Dictionary.json#surfaces",

			"",

			"",

			"",
		));
	}

	Ok(())
}

/// Reads Policy.json surface rows.
fn Policy(WaterDir:&Path, Rows:&mut BTreeSet<Row>) -> Result<(), String> {

	const LABEL:&str = "Target/Policy.json";

	let Doc = Ledger::Read(WaterDir, "Policy.json")?;

	let Surfaces = Ledger::Array(&Doc, "surfaces", LABEL)?;

	for (Index, Item) in Surfaces.iter().enumerate() {
		let Label = format!("{LABEL}: surfaces[{Index}]");

		let Surface = Ledger::Text(Item, "Surface", &Label)?;

		if Surface.is_empty() {
			return Err(format!(
				"Ledger_Malformed: {Label}: `Surface` is empty"
			));
		}

		Rows.insert(Row_Of(
			"Policy/Surface",

			&Surface,

			"Target/Policy.json#surfaces",

			"",

			"",

			"",
		));
	}

	Ok(())
}

/// Reads Map/Mountain.json exact surface rows.
fn Map(WaterDir:&Path, Rows:&mut BTreeSet<Row>) -> Result<(), String> {

	const LABEL:&str = "Target/Map/Mountain.json";

	let Doc = Ledger::Read(WaterDir, "Map/Mountain.json")?;

	let Files = Ledger::Array(&Doc, "files", LABEL)?;

	for (Index, Item) in Files.iter().enumerate() {
		let Label = format!("{LABEL}: files[{Index}]");

		let Surface = Ledger::Text(Item, "surface", &Label)?;

		let Tile = Ledger::Text(Item, "tile", &Label)?;

		if Surface.is_empty() || Tile.is_empty() {
			return Err(format!(
				"Ledger_Malformed: {Label}: `surface` and `tile` must be non-empty"
			));
		}

		Rows.insert(Row_Of(
			"Map/Tile",

			&Surface,

			"Target/Map/Mountain.json#files",

			"",

			"",

			"",
		));
	}

	Ok(())
}

/// Builds one research row with the fixed gate and provenance.
fn Row_Of(
	Kind:&str,

	Key:&str,

	Source:&str,

	Shape:&str,

	Method:&str,

	Signature:&str,
) -> Row {

	Row {
		Kind:Kind.to_owned(),

		Key:Key.to_owned(),

		Source:Source.to_owned(),

		Shape:Shape.to_owned(),

		Method:Method.to_owned(),

		Signature:Signature.to_owned(),

		Proposed:Key.to_ascii_lowercase().contains("proposed"),

		Gate:GATE.to_owned(),

		Provenance:PROVENANCE.to_owned(),
	}
}

/// Builds the Protocol method signature from its ledger params and return.
fn Method_Signature(
	Value:&Value,

	Method:&str,

	Label:&str,
) -> Result<String, String> {

	let Return = Ledger::Text(Value, "return", Label)?;

	let Params = Ledger::Array(Value, "params", Label)?;

	let mut Parts:Vec<String> = Vec::with_capacity(Params.len());

	for (Index, Param) in Params.iter().enumerate() {
		let Param_Label = format!("{Label}.params[{Index}]");

		let Name = Ledger::Text(Param, "name", &Param_Label)?;

		let Type = Ledger::Text(Param, "type", &Param_Label)?;

		let Optional = Ledger::Bool(Param, "optional", &Param_Label)?;

		let Rest = Ledger::Bool(Param, "rest", &Param_Label)?;

		let Prefix = if Rest { "..." } else { "" };

		let Suffix = if Optional { "?" } else { "" };

		Parts.push(format!("{Prefix}{Name}{Suffix}: {Type}"));
	}

	Ok(format!("{Method}({}): {Return}", Parts.join(", ")))
}

/// Builds the Schema API function signature from its ledger params and return.
fn API_Signature(
	Value:&Value,

	Name:&str,

	Returns:&str,

	Label:&str,
) -> Result<String, String> {

	let Params = Ledger::Array(Value, "params", Label)?;

	let mut Parts:Vec<String> = Vec::with_capacity(Params.len());

	for (Index, Param) in Params.iter().enumerate() {
		let Param_Label = format!("{Label}.params[{Index}]");

		let Name = Ledger::Text(Param, "name", &Param_Label)?;

		let Type = Ledger::Text(Param, "type", &Param_Label)?;

		let Optional = Ledger::Bool(Param, "optional", &Param_Label)?;

		let Suffix = if Optional { "?" } else { "" };

		Parts.push(format!("{Name}{Suffix}: {Type}"));
	}

	Ok(format!("{Name}({}): {Returns}", Parts.join(", ")))
}

/// Counts rows by one string field.
fn Counts<F>(Rows:&[Row], Field:F) -> BTreeMap<String, usize>
where
	F: Fn(&Row) -> &str, {

	let mut Out:BTreeMap<String, usize> = BTreeMap::new();

	for Row in Rows {
		*Out.entry(Field(Row).to_owned()).or_insert(0) += 1;
	}

	Out
}

/// Renders the generated `Keys.rs` research fixture text.
fn Rust_Text(Rows:&[Row]) -> String {

	let mut Out = String::new();

	Out.push_str(
		"//! # ResearchKeys::Fixture: generated research-only source keys\n//!\n\
		 //! Generated by `ResearchKeys` from `Element/Water/Target` ledgers; do not\n\
		 //! edit. Research/driver only: never product truth and never imported by a\n\
		 //! product crate.\n\n\
		 #[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct Row {\n\
		 \tpub Kind: &'static str,\n\tpub Key: &'static str,\n\tpub Source: &'static str,\n\
		 \tpub Shape: &'static str,\n\tpub Method: &'static str,\n\
		 \tpub Signature: &'static str,\n\tpub Proposed: bool,\n\tpub Gate: &'static str,\n\
		 \tpub Provenance: &'static str,\n}\n\n\
		 pub const KEYS: &[Row] = &[\n",
	);

	for Row in Rows {
		let _ = writeln!(
			Out,

			"\tRow {{ Kind: {}, Key: {}, Source: {}, Shape: {}, Method: {}, Signature: {}, Proposed: {}, Gate: {}, Provenance: {} }},",

			Literal(&Row.Kind),

			Literal(&Row.Key),

			Literal(&Row.Source),

			Literal(&Row.Shape),

			Literal(&Row.Method),

			Literal(&Row.Signature),

			Row.Proposed,

			Literal(&Row.Gate),

			Literal(&Row.Provenance),
		);
	}

	Out.push_str("];\n");

	Out
}

/// Renders one escaped Rust string literal.
fn Literal(Text:&str) -> String {

	format!("\"{}\"", Hosted::Escape::Rust(Text))
}
