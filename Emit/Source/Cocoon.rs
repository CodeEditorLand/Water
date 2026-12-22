//! # Emit::Cocoon: Cocoon's typed MainContext protocol table
//!
//! ## Contract
//!
//! - `Surfaces(<WaterDir>) -> Result<Vec<String>, String>`: reads
//!   `<WaterDir>/Protocol.json` and returns the sorted `ExtHostRPC/<Shape>`
//!   surfaces so `Emit::Fn` can gate every Cocoon surface before any write.
//! - `Write_Cocoon(<Cocoon>, <WaterDir>) -> Result<usize, String>`: reads
//!   `<WaterDir>/Protocol.json` (`proxyOrder` 89 `MainContext` identifiers and
//!   `shapeMethods` 565 `$` methods over them), `<WaterDir>/Policy.json` (one
//!   row per `ExtHostRPC/<Shape>` surface with `Reason`, `Witness`,
//!   `Evidence`), `<WaterDir>/Harness/Events.json` (optional observed
//!   `ExtHostRPC/MainThread*` ports; a missing file means no observations) and
//!   `<WaterDir>/RouteState.json` (or `<WaterDir>/Target/RouteState.json`;
//!   per-surface `State`, `Corroborated`, `Product` and `Corroboration`), then
//!   writes
//!   `<Cocoon>/Configuration/Generated/MainContext.ts` and its
//!   `.Water_Emit.json` manifest, returning the number of files emitted.
//! - `MUST` gate every `MainContext` surface through `Gate::Require`
//!   (`ProductTile` only) before any write; a missing ledger refuses as
//!   `RouteState_Missing`, an invalid one as `RouteState_Invalid:<reason>`, and
//!   a non-product surface as `Emit refused: Non_Product_Surface: ...`.
//! - `MUST` classify every declared method deterministically as `Relay`
//!   (workbench-owned call forwarded to Mountain/Vine): `Relay` is the default
//!   for every declared method and `Upstream` remains a reserved table kind
//!   that is no longer emitted. Evidence is
//!   `observed:Harness/Events.json:<Surface>/$<m>` when the method pair is
//!   observed in `Harness/Events.json`, else
//!   `Rest:extHost.protocol:<Surface>/$<m>` (also used when `Events.json` is
//!   missing). `Native` replies are Cocoon's authored override
//!   (`NativeHandlers`) and are not emitted here.
//! - `MUST` emit `MainContextShapeRow`/`MainContextMethodRow` interfaces,
//!   `MAIN_CONTEXT_ROWS` (sorted by `Shape`, `Methods` sorted),
//!   `MAIN_CONTEXT_METHODS` (sorted by `Surface` then `Method`),
//!   `MAIN_CONTEXT_COUNT`, `METHOD_COUNT`, `RELAY_COUNT`, `UPSTREAM_COUNT`,
//!   `DIGEST` (SHA-256 of the canonical method rows `Surface\tMethod\tKind\t
//!   Evidence\n`), `Find_Shape(Surface)` and `Find_Method(Surface, Method)`
//!   through the sibling `MainContext.ts` template compiled by
//!   `Compile::Template!`.
//! - `MUST` write a sorted `.Water_Emit.json` manifest and remove stale files
//!   recorded in the previous manifest while preserving non-manifest files.
//! - Refuses a missing/malformed `Protocol.json`, `Policy.json` or
//!   `RouteState.json` and a malformed `Harness/Events.json` as
//!   `<Name>_Missing` / `<Name>_Invalid:<reason>` (mechanism: `Result`); a
//!   missing `Harness/Events.json` is treated as no observations.
//!
//! ## Limits
//!
//! - Classifies only declared `ExtHostRPC/MainThread*` protocol methods; it
//!   does not read Cocoon source or author `Native` replies.
//! - Does not parse or typecheck TypeScript; Cocoon's own `tsconfig.check`
//!   verifies the generated table.
//!
//! Because: Cocoon's `MainContext` identifier/method set and Water-owned
//! classification must come from Water's ledgers, not a hand-written table.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// Manifest file recording the relative paths this generator emitted.
const MANIFEST:&str = ".Water_Emit.json";

/// Tracks the MainContext.ts template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("MainContext.ts");

/// Compiled `MainContext.ts` template (Rest, build time).
const Template:&str = Compile::Template!("Source/MainContext.ts");

/// One `MainContext` shape row.
struct ShapeRow {

	/// Sorted `$` methods declared on the shape.
	Methods:Vec<String>,

	/// Number of methods classified `Relay` on this shape.
	Relay:usize,

	/// Shape name (`MainThread*Shape`).
	Shape:String,

	/// `RouteState.json` state (always `ProductTile`).
	State:String,

	/// Exact Water surface identity `ExtHostRPC/<Shape>`.
	Surface:String,

	/// Number of methods classified `Upstream` on this shape.
	Upstream:usize,
}

/// One `MainContext` method row.
struct MethodRow {

	/// Non-empty classification evidence.
	Evidence:String,

	/// Classification kind (`Relay` or `Upstream`).
	Kind:String,

	/// `$` method name.
	Method:String,

	/// Shape name.
	Shape:String,

	/// Exact Water surface identity `ExtHostRPC/<Shape>`.
	Surface:String,
}

/// Reads and parses one required JSON artifact at `Path`.
fn Parse_Json(Path:&Path, Prefix:&str) -> Result<Value, String> {

	let Some(Text) = Hosted::File::ReadOptional::Fn(Path) else {
		return Err(format!("{}_Missing: {}", Prefix, Path.display()));
	};

	Tabular::JSON::Parse(&Text)
		.map_err(|Error| format!("{}_Invalid:{}", Prefix, Error))
}

/// Reads and parses a required JSON artifact under `Prefix`; the R2P2 ledger
/// falls back to `<WaterDir>/Target/RouteState.json`.
fn Read_Json(
	WaterDir:&Path,

	Relative:&str,

	Prefix:&str,
) -> Result<Value, String> {

	let Path = WaterDir.join(Relative);

	if Path.is_file() {
		return Parse_Json(&Path, Prefix);
	}

	if Relative == "RouteState.json" {
		let Target = WaterDir.join("Target").join(Relative);

		if Target.is_file() {
			return Parse_Json(&Target, Prefix);
		}
	}

	Err(format!("{}_Missing: {}", Prefix, Path.display()))
}

/// Reads a required non-empty string field.
fn Text_Field(Value:&Value, Name:&str, Prefix:&str) -> Result<String, String> {

	Value
		.get(Name)
		.and_then(Value::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.map(str::to_string)
		.ok_or_else(|| format!("{}_Invalid:{}", Prefix, Name))
}

/// Reads `proxyOrder` shape names and `shapeMethods` method lists.
fn Read_Protocol(WaterDir:&Path) -> Result<Vec<(String, Vec<String>)>, String> {

	let Value = Read_Json(WaterDir, "Protocol.json", "Protocol")?;

	let Order = Value
		.get("proxyOrder")
		.and_then(Value::as_array)
		.ok_or_else(|| "Protocol_Invalid:proxyOrder".to_string())?;

	let Methods = Value
		.get("shapeMethods")
		.and_then(Value::as_object)
		.ok_or_else(|| "Protocol_Invalid:shapeMethods".to_string())?;

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Shapes:Vec<(String, Vec<String>)> = Vec::new();

	for Item in Order {
		let Shape = Item
			.as_str()
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| "Protocol_Invalid:proxyOrder.row".to_string())?
			.to_string();

		if !Seen.insert(Shape.clone()) {
			return Err(format!("Protocol_Invalid:duplicate:{}", Shape));
		}

		let mut Names:BBTreeSet<String> = BBTreeSet::new();

		if let Some(List) = Methods.get(&Shape) {
			let Items = List
				.as_array()
				.ok_or_else(|| format!("Protocol_Invalid:methods:{}", Shape))?;

			for Method in Items {
				if !Names.insert(
					Method
						.as_str()
						.filter(|Item| Item.starts_with('$') && Item.len() > 1)
						.ok_or_else(|| {
							format!("Protocol_Invalid:method:{}", Shape)
						})?
						.to_string(),
				) {
					return Err(format!(
						"Protocol_Invalid:duplicate_method:{}",

						Shape
					));
				}
			}
		}

		Shapes.push((Shape, Names.into_iter().collect()));
	}

	if Shapes.is_empty() {
		return Err("Protocol_Invalid:empty_proxyOrder".into());
	}

	Shapes.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Shapes)
}

/// Reads `Policy.json` and returns the `Reason`/`Evidence` witness per surface.
fn Read_Policy(
	WaterDir:&Path,

	Surfaces:&BBTreeSet<String>,
) -> Result<Vec<String>, String> {

	let Value = Read_Json(WaterDir, "Policy.json", "Policy")?;

	let Rows = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "Policy_Invalid:surfaces".to_string())?;

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		let Surface = Text_Field(Row, "Surface", "Policy")?;

		if !Surfaces.contains(&Surface) {
			continue;
		}

		let Reason = Text_Field(Row, "Reason", "Policy")?;

		let Witness = Row
			.get("Witness")
			.and_then(Value::as_array)
			.filter(|Items| !Items.is_empty())
			.ok_or_else(|| format!("Policy_Invalid:witness:{}", Surface))?;

		let Evidence = Row
			.get("Evidence")
			.and_then(Value::as_array)
			.filter(|Items| !Items.is_empty())
			.ok_or_else(|| format!("Policy_Invalid:evidence:{}", Surface))?;

		if Reason.trim().is_empty() {
			return Err(format!("Policy_Invalid:reason:{}", Surface));
		}

		let _ = (Witness, Evidence);

		Seen.insert(Surface);
	}

	for Surface in Surfaces.iter() {
		if !Seen.contains(Surface) {
			return Err(format!("Policy_Missing:{}", Surface));
		}
	}

	Ok(Seen.into_iter().collect())
}

/// Resolves one observed `MainThread` port name to a declared shape.
fn Resolve_Shape(Name:&str, Known:&BBTreeSet<String>) -> Option<String> {

	if Name == "MainThreadChatSkills"
		&& Known.contains("MainThreadLanguageModelToolsShape")

	{
		return Some("MainThreadLanguageModelToolsShape".to_string());
	}

	if Known.contains(Name) {
		return Some(Name.to_string());
	}

	let Shape = format!("{}Shape", Name);

	if Known.contains(&Shape) {
		return Some(Shape);
	}

	if let Some(Position) = Name.find(|Item:char| Item.is_ascii_digit()) {
		let (Base, Digits) = Name.split_at(Position);

		let Candidate = format!("{}Shape{}", Base, Digits);

		if Known.contains(&Candidate) {
			return Some(Candidate);
		}
	}

	None
}

/// Reads observed `MainThread` method pairs from `Harness/Events.json`.
///
/// A missing `Harness/Events.json` yields no observations; a malformed file
/// still refuses as `Events_Invalid:<reason>`.
fn Read_Observed(
	WaterDir:&Path,

	Shapes:&[(String, Vec<String>)],
) -> Result<BBTreeSet<String>, String> {

	let Path = WaterDir.join("Harness/Events.json");

	if !Path.is_file() {
		return Ok(BBTreeSet::new());
	}

	let Value = Parse_Json(&Path, "Events")?;

	let Events = Value
		.get("events")
		.and_then(Value::as_array)
		.ok_or_else(|| "Events_Invalid:events".to_string())?;

	let mut Known:BBTreeSet<String> = BBTreeSet::new();

	for (Shape, _) in Shapes.iter() {
		Known.insert(Shape.clone());
	}

	let mut Methods:BBTreeSet<String> = BBTreeSet::new();

	let mut Observed:BBTreeSet<String> = BBTreeSet::new();

	for (Shape, List) in Shapes.iter() {
		for Method in List.iter() {
			Methods.insert(format!("ExtHostRPC/{}/{}", Shape, Method));
		}
	}

	for Event in Events {
		let Port =
			Event.get("Port").and_then(Value::as_str).unwrap_or_default();

		if !Port.starts_with("ExtHostRPC/MainThread") {
			continue;
		}

		let Some(Index) = Port.find("/$") else {
			continue;
		};

		let Name = &Port["ExtHostRPC/".len()..Index];

		let Method = &Port[Index + 1..];

		let Some(Shape) = Resolve_Shape(Name, &Known) else {
			continue;
		};

		let Key = format!("ExtHostRPC/{}/{}", Shape, Method);

		if Methods.contains(&Key) {
			Observed.insert(Key);
		}
	}

	Ok(Observed)
}

/// Default classification kind for every declared method: a workbench-owned
/// call forwarded to Mountain/Vine. `Upstream` remains a reserved table kind
/// for schema compatibility but is no longer emitted.
const DEFAULT_KIND:&str = "Relay";

/// Classifies one declared method: always `Relay`, with observation deciding
/// only the evidence (`observed:...` when seen, else `Rest:...`).
fn Classify_Method(Key:&str, Observed:&BBTreeSet<String>) -> (String, String) {

	let Evidence = if Observed.contains(Key) {
		format!("observed:Harness/Events.json:{}", Key)
	} else {
		format!("Rest:extHost.protocol:{}", Key)
	};

	(DEFAULT_KIND.to_string(), Evidence)
}

/// One validated `RouteState.json` product row.
struct ProductRow {

	/// Whether the row is corroborated (`true` required).
	Corroborated:bool,

	/// Whether the row is product (`true` required).
	Product:bool,

	/// Ledger state (`ProductTile` required).
	State:String,
}

/// Reads `RouteState.json` and validates every `MainContext` surface row.
fn Read_Products(
	WaterDir:&Path,

	Surfaces:&[String],
) -> Result<Vec<ProductRow>, String> {

	let Value = Read_Json(WaterDir, "RouteState.json", "RouteState")?;

	let Rows = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "RouteState_Invalid:surfaces".to_string())?;

	let mut By_Surface:Vec<(String, ProductRow)> = Vec::new();

	for Row in Rows {
		let Some(Surface) = Row.get("Surface").and_then(Value::as_str) else {
			return Err("RouteState_Invalid:surface".into());
		};

		if !Surfaces.iter().any(|Item| Item == Surface) {
			continue;
		}

		let State = Row
			.get("State")
			.and_then(Value::as_str)
			.unwrap_or_default()
			.to_string();

		let Corroborated =
			Row.get("Corroborated").and_then(Value::as_bool).unwrap_or(false);

		let Product =
			Row.get("Product").and_then(Value::as_bool).unwrap_or(false);

		if State != "ProductTile" || !Corroborated || !Product {
			return Err(format!("RouteState_Invalid:non_product:{}", Surface));
		}

		if By_Surface.iter().any(|(Item, _)| Item == Surface) {
			return Err(format!("RouteState_Invalid:duplicate:{}", Surface));
		}

		let Corroboration =
			Row.get("Corroboration").and_then(Value::as_object).ok_or_else(
				|| format!("RouteState_Invalid:corroboration:{}", Surface),
			)?;

		let Independent = Corroboration
			.get("Independent")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let Agree = Corroboration
			.get("Agree")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let Witness = Corroboration
			.get("Witness")
			.and_then(Value::as_str)
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| format!("RouteState_Invalid:witness:{}", Surface))?;

		if !Independent || !Agree {
			return Err(format!("RouteState_Invalid:non_product:{}", Surface));
		}

		let _ = Witness;

		By_Surface.push((
			Surface.to_string(),

			ProductRow { Corroborated, Product, State },
		));
	}

	let mut Out:Vec<ProductRow> = Vec::new();

	for Surface in Surfaces {
		let Some(Position) =
			By_Surface.iter().position(|(Item, _)| Item == Surface)

		else {
			return Err(format!("RouteState_Invalid:missing:{}", Surface));
		};

		Out.push(By_Surface.remove(Position).1);
	}

	Ok(Out)
}

/// Renders one shape row object literal.
fn Shape_Text(Row:&ShapeRow) -> String {

	let Methods:Vec<String> = Row
		.Methods
		.iter()
		.map(|Method| Hosted::TS::Quote::Fn(Method))
		.collect();

	Hosted::TS::InlineObject::Fn(&[
		Hosted::TS::Property::Fn("Corroborated", &Hosted::TS::Bool::Fn(true)),

		Hosted::TS::Property::Fn(
			"Methods",

			&Hosted::TS::InlineArray::Fn(&Methods),
		),

		Hosted::TS::Property::Fn("Product", &Hosted::TS::Bool::Fn(true)),

		Hosted::TS::Property::Fn("Relay", &Hosted::TS::Number::Fn(Row.Relay)),

		Hosted::TS::Property::Fn("Shape", &Hosted::TS::Quote::Fn(&Row.Shape)),

		Hosted::TS::Property::Fn("State", &Hosted::TS::Quote::Fn(&Row.State)),

		Hosted::TS::Property::Fn(
			"Surface",

			&Hosted::TS::Quote::Fn(&Row.Surface),
		),

		Hosted::TS::Property::Fn(
			"Upstream",

			&Hosted::TS::Number::Fn(Row.Upstream),
		),
	])
}

/// Renders one method row object literal.
fn Method_Text(Row:&MethodRow) -> String {

	Hosted::TS::InlineObject::Fn(&[
		Hosted::TS::Property::Fn(
			"Evidence",

			&Hosted::TS::Quote::Fn(&Row.Evidence),
		),

		Hosted::TS::Property::Fn("Kind", &Hosted::TS::Quote::Fn(&Row.Kind)),

		Hosted::TS::Property::Fn("Method", &Hosted::TS::Quote::Fn(&Row.Method)),

		Hosted::TS::Property::Fn("Shape", &Hosted::TS::Quote::Fn(&Row.Shape)),

		Hosted::TS::Property::Fn(
			"Surface",

			&Hosted::TS::Quote::Fn(&Row.Surface),
		),
	])
}

/// Renders `Configuration/Generated/MainContext.ts`.
fn MainContext_Source(
	Shapes:&[ShapeRow],

	Methods:&[MethodRow],

	Digest:&str,

	Relay:usize,

	Upstream:usize,
) -> String {

	let ShapeItems:Vec<String> = Shapes.iter().map(Shape_Text).collect();

	let MethodItems:Vec<String> = Methods.iter().map(Method_Text).collect();

	let Shapes_Text = Hosted::TS::Const_Satisfies::Fn(
		&Hosted::TS::Array::Fn(&ShapeItems),

		"readonly MainContextShapeRow[]",
	);

	let Methods_Text = Hosted::TS::Const_Satisfies::Fn(
		&Hosted::TS::Array::Fn(&MethodItems),

		"readonly MainContextMethodRow[]",
	);

	let ShapeMap_Type = Hosted::TS::Generic::Fn(
		"Readonly",

		&[Hosted::TS::Generic::Fn(
			"Record",

			&["string".to_string(), "MainContextShapeRow".to_string()],
		)],
	);

	let MethodMap_Type = Hosted::TS::Generic::Fn(
		"Readonly",

		&[Hosted::TS::Generic::Fn(
			"Record",

			&["string".to_string(), "MainContextMethodRow".to_string()],
		)],
	);

	let ShapeMap_Expr = Hosted::TS::Invoke_Lines::Fn(
		"Object",

		"fromEntries",

		&[Hosted::TS::Invoke_Function::Fn(
			&Hosted::TS::Member::Fn("MAIN_CONTEXT_ROWS", "map"),

			&Hosted::TS::Arrow::Fn(
				None,

				&["Row".to_string()],

				None,

				&Hosted::TS::InlineArray::Fn(&[
					Hosted::TS::Member::Fn("Row", "Surface"),

					"Row".to_string(),
				]),
			),
		)],
	);

	let ShapeMap_Text = Hosted::TS::As::Fn(
		&Hosted::TS::As::Fn(&ShapeMap_Expr, "unknown"),

		&ShapeMap_Type,
	);

	let MethodKey = Hosted::TS::Template::Fn(
		&["", "/", ""],

		&[
			Hosted::TS::Member::Fn("Row", "Surface"),

			Hosted::TS::Member::Fn("Row", "Method"),
		],
	);

	let MethodMap_Expr = Hosted::TS::Invoke_Lines::Fn(
		"Object",

		"fromEntries",

		&[Hosted::TS::Invoke_Function::Fn(
			&Hosted::TS::Member::Fn("MAIN_CONTEXT_METHODS", "map"),

			&Hosted::TS::Arrow::Fn(
				None,

				&["Row".to_string()],

				None,

				&Hosted::TS::InlineArray::Fn(&[MethodKey, "Row".to_string()]),
			),
		)],
	);

	let MethodMap_Text = Hosted::TS::As::Fn(
		&Hosted::TS::As::Fn(&MethodMap_Expr, "unknown"),

		&MethodMap_Type,
	);

	Hosted::Template::Apply::Fn(
		Template,

		&[
			("__SHAPES__", &Shapes_Text),

			("__METHODS__", &Methods_Text),

			("__SHAPE_COUNT__", &Hosted::TS::Number::Fn(Shapes.len())),

			("__METHOD_COUNT__", &Hosted::TS::Number::Fn(Methods.len())),

			("__RELAY_COUNT__", &Hosted::TS::Number::Fn(Relay)),

			("__UPSTREAM_COUNT__", &Hosted::TS::Number::Fn(Upstream)),

			("__DIGEST__", &Hosted::TS::Quote::Fn(Digest)),

			("__SHAPE_MAP__", &ShapeMap_Text),

			("__METHOD_MAP__", &MethodMap_Text),
		],
	)
}

/// Returns the sorted `ExtHostRPC/<Shape>` surfaces declared by
/// `<WaterDir>/Protocol.json` so `Emit::Fn` can gate them before any write.
///
/// # Errors
///
/// Returns `Protocol_Missing` or `Protocol_Invalid:<reason>` when the protocol
/// is absent or malformed.
pub fn Surfaces(WaterDir:&Path) -> Result<Vec<String>, String> {

	let Shapes = Read_Protocol(WaterDir)?;

	let Surfaces:BBTreeSet<String> = Shapes
		.iter()
		.map(|(Shape, _)| format!("ExtHostRPC/{}", Shape))
		.collect();

	Ok(Surfaces.into_iter().collect())
}

/// Writes Cocoon's generated `MainContext.ts` and returns the number of files
/// emitted.
///
/// # Errors
///
/// Returns `Protocol_Missing`/`Protocol_Invalid`, `Policy_Missing`/
/// `Policy_Invalid`, `Events_Invalid` (a missing `Harness/Events.json` is not
/// an error), `RouteState_Missing`/`RouteState_Invalid` or
/// `Emit refused: Non_Product_Surface: ...` when an input is absent, malformed
/// or not a promoted `ProductTile`.
pub fn Write_Cocoon(Cocoon:&Path, WaterDir:&Path) -> Result<usize, String> {

	let Shapes = Read_Protocol(WaterDir)?;

	let Surfaces:BBTreeSet<String> = Shapes
		.iter()
		.map(|(Shape, _)| format!("ExtHostRPC/{}", Shape))
		.collect();

	let Surface_List:Vec<String> = Surfaces.iter().cloned().collect();

	let _ = Read_Policy(WaterDir, &Surfaces)?;

	let Observed = Read_Observed(WaterDir, &Shapes)?;

	let Products = Read_Products(WaterDir, &Surface_List)?;

	crate::Gate::Require(WaterDir, &Surface_List)?;

	let mut ShapeRows:Vec<ShapeRow> = Vec::new();

	let mut MethodRows:Vec<MethodRow> = Vec::new();

	let mut Canonical = String::new();

	let mut Relay = 0usize;

	let mut Upstream = 0usize;

	for ((Shape, Methods), Product) in Shapes.iter().zip(Products.iter()) {
		let Surface = format!("ExtHostRPC/{}", Shape);

		let mut Shape_Relay = 0usize;

		let mut Shape_Upstream = 0usize;

		for Method in Methods.iter() {
			let Key = format!("{}/{}", Surface, Method);

			let (Kind, Evidence) = Classify_Method(&Key, &Observed);

			if Kind == "Relay" {
				Shape_Relay += 1;

				Relay += 1;
			} else {
				Shape_Upstream += 1;

				Upstream += 1;
			}

			Canonical.push_str(&format!(
				"{}\t{}\t{}\t{}\n",

				Surface, Method, Kind, Evidence
			));

			MethodRows.push(MethodRow {
				Evidence,

				Kind,

				Method:Method.clone(),

				Shape:Shape.clone(),

				Surface:Surface.clone(),
			});
		}

		ShapeRows.push(ShapeRow {
			Methods:Methods.clone(),

			Relay:Shape_Relay,

			Shape:Shape.clone(),

			State:Product.State.clone(),

			Surface,

			Upstream:Shape_Upstream,
		});
	}

	let Digest = Hosted::Digest::Bytes_Fn(Canonical.as_bytes());

	let Source =
		MainContext_Source(&ShapeRows, &MethodRows, &Digest, Relay, Upstream);

	let Generated = match crate::Tree::Generated(Cocoon, "Cocoon") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Cocoon".to_string()
			);
		},
	};

	Hosted::File::Ensure::Fn(&Generated)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	crate::Write::Fn(&Generated.join("MainContext.ts"), &Source)?;

	Emitted.insert("MainContext.ts".into());

	crate::Emit::Write_Manifest(&Generated, &Emitted)?;

	Ok(Emitted.len())
}
