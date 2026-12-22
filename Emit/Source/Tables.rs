//! # Emit::Tables: typed TypeScript tables from Water's ledger artifacts
//!
//! ## Contract
//!
//! - `Read(<WaterDir>) -> Result<Tables, String>`: reads optional
//!   `<WaterDir>/{Policy,Shortcuts,UI,Protocol}.json` into validated, sorted
//!   rows before any file is written; an absent artifact yields `None`.
//! - `Retain_Product(<Product>)`: retains only policy and shortcut rows whose
//!   surface is in the `ProductTile` set supplied by the caller.
//! - `Write(<Generated>, <Tables>, <Emitted>) -> Result<usize, String>`:
//!   renders `Policy.ts` (surface -> effect/strategy/channel), `Shortcuts.ts`
//!   (shortcut entry rows), `UI.ts` (scenario rows + counts) and `Protocol.ts`
//!   (shape/method rows + counts) as typed TypeScript through their sibling
//!   `Policy.ts`/`Shortcuts.ts`/`UI.ts`/`Protocol.ts` templates compiled by
//!   `Compile::Template!`, records each emitted filename in `Emitted`, and
//!   returns the file count.
//! - `MUST` refuse malformed artifacts before writing any table
//!   (`Policy_Invalid`, `Shortcuts_Invalid`, `UI_Invalid`, `Protocol_Invalid`).
//! - `MUST` sort every table deterministically and keep duplicate keys out.
//!
//! ## Limits
//!
//! - Emits only tables whose source JSON exists; stale cleanup belongs to the
//!   caller's manifest.
//! - Does not typecheck TypeScript; the Element's own `tsconfig.check` verifies
//!   the generated tree.
//!
//! Because: the per-Element surface tree carries one typed row per Water
//! ledger surface so consumers never parse Water's JSON at runtime.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// Tracks the Policy.ts template so cargo rebuilds when it changes.
const _Policy_Template_Source:&str = include_str!("Policy.ts");

/// Compiled `Policy.ts` template (Rest, build time).
const Policy_Template:&str = Compile::Template!("Source/Policy.ts");

/// Tracks the Shortcuts.ts template so cargo rebuilds when it changes.
const _Shortcuts_Template_Source:&str = include_str!("Shortcuts.ts");

/// Compiled `Shortcuts.ts` template (Rest, build time).
const Shortcuts_Template:&str = Compile::Template!("Source/Shortcuts.ts");

/// Tracks the UI.ts template so cargo rebuilds when it changes.
const _UI_Template_Source:&str = include_str!("UI.ts");

/// Compiled `UI.ts` template (Rest, build time).
const UI_Template:&str = Compile::Template!("Source/UI.ts");

/// Tracks the Protocol.ts template so cargo rebuilds when it changes.
const _Protocol_Template_Source:&str = include_str!("Protocol.ts");

/// Compiled `Protocol.ts` template (Rest, build time).
const Protocol_Template:&str = Compile::Template!("Source/Protocol.ts");

/// One policy row: a surface classified by effect, strategy and channel.
struct PolicyRow {

	/// Host channel the surface reaches (empty for pure surfaces).
	Channel:String,

	/// Effect class from `Policy.json`.
	Effect:String,

	/// Whether the surface is skipped by fuzzing.
	Skip:bool,

	/// Deterministic test strategy.
	Strategy:String,

	/// Exact surface identity.
	Surface:String,
}

/// One shortcut entry row: a surface plus one `(Args, Result)` pair.
struct ShortcutRow {

	/// Serialized argument JSON.
	Args:String,

	/// Shortcut kind (`default`, `grammar`, `handler` or `pure`).
	Kind:String,

	/// Dispatch provider.
	Provider:String,

	/// Serialized result JSON.
	Result:String,

	/// Exact surface identity.
	Surface:String,
}

/// One UI scenario row.
struct UIRow {

	/// Command id the scenario drives.
	Command:String,

	/// Optional menu container.
	Container:Option<String>,

	/// Unique scenario id.
	ID:String,

	/// Scenario kind (`command`, `menu` or `view`).
	Kind:String,

	/// Optional menu id.
	Menu:Option<String>,

	/// Optional title or `when` clause.
	Title:Option<String>,

	/// Optional view id.
	View:Option<String>,
}

/// Validated UI scenarios and their derived counts.
struct UI {

	/// Sorted scenario rows.
	Rows:Vec<UIRow>,
}

/// One protocol shape row with its sorted method list.
struct ProtocolShape {

	/// Sorted `$` methods declared on the shape.
	Methods:Vec<String>,

	/// Shape name.
	Name:String,
}

/// Summary counts copied from `Protocol.json`.
struct ProtocolCounts {

	/// Number of `$` method declarations.
	DollarMethods:usize,

	/// Number of proxy identifiers.
	ProxyIdentifiers:usize,

	/// Number of `register*` methods.
	RegisterMethods:usize,

	/// Number of shapes present in `shapeMethods`.
	ShapeMethods:usize,

	/// Number of declared shape names.
	ShapeNames:usize,

	/// Number of declared shapes.
	Shapes:usize,
}

/// Validated protocol shapes, flat methods and counts.
struct Protocol {

	/// Summary counts.
	Counts:ProtocolCounts,

	/// Sorted shapes.
	Shapes:Vec<ProtocolShape>,
}

/// All optional typed tables read from a Water directory.
pub struct Tables {

	/// Optional policy rows.
	Policy:Option<Vec<PolicyRow>>,

	/// Optional protocol summary.
	Protocol:Option<Protocol>,

	/// Optional shortcut entry rows.
	Shortcuts:Option<Vec<ShortcutRow>>,

	/// Optional UI scenarios.
	UI:Option<UI>,
}

impl Tables {

	/// Returns the sorted unique surface names carried by the optional policy
	/// and shortcut tables; UI scenarios and protocol shapes are not surface
	/// rows.
	pub fn Surfaces(&self) -> Vec<String> {
		let mut Out:BBTreeSet<String> = BBTreeSet::new();

		if let Some(Rows) = &self.Policy {
			for Row in Rows {
				Out.insert(Row.Surface.clone());
			}
		}

		if let Some(Rows) = &self.Shortcuts {
			for Row in Rows {
				Out.insert(Row.Surface.clone());
			}
		}

		Out.into_iter().collect()
	}

	/// Retains only policy and shortcut rows whose surface is in `Product`.
	pub fn Retain_Product(&mut self, Product:&BBTreeSet<String>) {
		if let Some(Rows) = &mut self.Policy {
			Rows.retain(|Row| Product.contains(&Row.Surface));
		}

		if let Some(Rows) = &mut self.Shortcuts {
			Rows.retain(|Row| Product.contains(&Row.Surface));
		}
	}
}

/// Reads an optional JSON artifact, parsing errors under `Prefix`.
fn Read_Optional(
	WaterDir:&Path,

	Name:&str,

	Prefix:&str,
) -> Result<Option<Value>, String> {

	let Path = WaterDir.join(Name);

	let Some(Text) = Hosted::File::ReadOptional::Fn(&Path) else {
		return Ok(None);
	};

	Ok(Some(
		Hosted::JSON::Parse::Fn(&Text)
			.map_err(|Error| format!("{}:{}", Prefix, Error))?,
	))
}

/// Reads a required string field.
fn Text_Field(Value:&Value, Name:&str, Prefix:&str) -> Result<String, String> {

	Value
		.get(Name)
		.and_then(Value::as_str)
		.map(str::to_string)
		.ok_or_else(|| format!("{}:{}", Prefix, Name))
}

/// Reads an optional string field.
fn Optional_Text(
	Value:&Value,

	Name:&str,

	Prefix:&str,
) -> Result<Option<String>, String> {

	match Value.get(Name) {
		None => Ok(None),

		Some(Item) => {
			Item.as_str()
				.map(|Text| Some(Text.to_string()))
				.ok_or_else(|| format!("{}:{}", Prefix, Name))
		},
	}
}

/// Reads a required boolean field.
fn Flag_Field(Value:&Value, Name:&str, Prefix:&str) -> Result<bool, String> {

	Value
		.get(Name)
		.and_then(Value::as_bool)
		.ok_or_else(|| format!("{}:{}", Prefix, Name))
}

/// Reads an optional non-negative integer field.
fn Count_Field(
	Value:&Value,

	Name:&str,

	Prefix:&str,
) -> Result<Option<usize>, String> {

	match Value.get(Name) {
		None => Ok(None),

		Some(Item) => {
			Item.as_u64()
				.map(|Count| Some(Count as usize))
				.ok_or_else(|| format!("{}:{}", Prefix, Name))
		},
	}
}

/// Renders one compact object row with the given field order.
fn Row_Literal(Fields:&[(&str, String)]) -> String {

	let Members = Fields
		.iter()
		.map(|(Name, Value)| Hosted::TS::Property::Fn(Name, Value))
		.collect::<Vec<_>>();

	Hosted::TS::InlineObject::Fn(&Members)
}

/// Reads and validates `<WaterDir>/Policy.json`.
fn Policy_Rows(WaterDir:&Path) -> Result<Option<Vec<PolicyRow>>, String> {

	let Some(Value) = Read_Optional(WaterDir, "Policy.json", "Policy_Invalid")?
	else {
		return Ok(None);
	};

	let List = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "Policy_Invalid:surfaces".to_string())?;

	let mut Rows = Vec::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Item in List {
		let Surface = Text_Field(Item, "Surface", "Policy_Invalid")?;

		if Surface.is_empty() {
			return Err("Policy_Invalid:empty_surface".into());
		}

		let Effect = Text_Field(Item, "Effect", "Policy_Invalid")?;

		if !matches!(
			Effect.as_str(),

			"External"
				| "Interactive"
				| "Mutating"
				| "Notify"
				| "Pure"
				| "Read"
		) {
			return Err(format!("Policy_Invalid:effect:{}", Effect));
		}

		let Strategy = Text_Field(Item, "Strategy", "Policy_Invalid")?;

		if !matches!(Strategy.as_str(), "Fuzz" | "Mock" | "Sandbox" | "Skip") {
			return Err(format!("Policy_Invalid:strategy:{}", Strategy));
		}

		let Channel = Text_Field(Item, "Channel", "Policy_Invalid")?;

		let Skip = Flag_Field(Item, "Skip", "Policy_Invalid")?;

		if !Seen.insert(Surface.clone()) {
			return Err(format!("Policy_Invalid:duplicate:{}", Surface));
		}

		Rows.push(PolicyRow { Channel, Effect, Skip, Strategy, Surface });
	}

	Rows.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	Ok(Some(Rows))
}

/// Renders `Configuration/Generated/Policy.ts`.
fn Policy_Source(Rows:&[PolicyRow]) -> String {

	let RowItems:Vec<String> = Rows
		.iter()
		.map(|Row| {
			Row_Literal(&[
				("channel", Hosted::TS::Quote::Fn(&Row.Channel)),

				("effect", Hosted::TS::Quote::Fn(&Row.Effect)),

				("skip", Hosted::TS::Bool::Fn(Row.Skip)),

				("strategy", Hosted::TS::Quote::Fn(&Row.Strategy)),

				("surface", Hosted::TS::Quote::Fn(&Row.Surface)),
			])
		})
		.collect();

	let Table_Text = Hosted::TS::Const_Satisfies::Fn(
		&Hosted::TS::Array::Fn(&RowItems),

		"readonly PolicyRow[]",
	);

	let Surfaces_Text = Hosted::TS::Invoke_Function::Fn(
		&Hosted::TS::Member::Fn("POLICY_TABLE", "map"),

		&Hosted::TS::Arrow::Fn(
			None,

			&["Row".to_string()],

			None,

			&Hosted::TS::Member::Fn("Row", "surface"),
		),
	);

	let Map_Type = Hosted::TS::Generic::Fn(
		"Readonly",

		&[Hosted::TS::Generic::Fn(
			"Record",

			&["PolicySurface".to_string(), "PolicyRow".to_string()],
		)],
	);

	let Map_Expr = Hosted::TS::Invoke_Lines::Fn(
		"Object",

		"fromEntries",

		&[Hosted::TS::Invoke_Function::Fn(
			&Hosted::TS::Member::Fn("POLICY_TABLE", "map"),

			&Hosted::TS::Arrow::Fn(
				None,

				&["Row".to_string()],

				None,

				&Hosted::TS::InlineArray::Fn(&[
					Hosted::TS::Member::Fn("Row", "surface"),

					"Row".to_string(),
				]),
			),
		)],
	);

	let Map_Text = Hosted::TS::As::Fn(
		&Hosted::TS::As::Fn(&Map_Expr, "unknown"),

		&Map_Type,
	);

	Hosted::Template::Apply::Fn(
		Policy_Template,

		&[
			("__TABLE__", &Table_Text),

			("__SURFACES__", &Surfaces_Text),

			("__MAP__", &Map_Text),
		],
	)
}

/// Reads and validates `<WaterDir>/Shortcuts.json` into entry rows.
fn Shortcut_Rows(WaterDir:&Path) -> Result<Option<Vec<ShortcutRow>>, String> {

	let Some(Value) =
		Read_Optional(WaterDir, "Shortcuts.json", "Shortcuts_Invalid")?
	else {
		return Ok(None);
	};

	let List = Value
		.get("shortcuts")
		.and_then(Value::as_array)
		.ok_or_else(|| "Shortcuts_Invalid:shortcuts".to_string())?;

	let mut Rows = Vec::new();

	for Item in List {
		let Surface = Text_Field(Item, "Surface", "Shortcuts_Invalid")?;

		if Surface.is_empty() {
			return Err("Shortcuts_Invalid:empty_surface".into());
		}

		let Provider = Item
			.get("Provider")
			.and_then(Value::as_str)
			.unwrap_or("Native")
			.to_string();

		if Provider.is_empty() {
			return Err("Shortcuts_Invalid:provider".into());
		}

		let Kind = Item
			.get("Kind")
			.and_then(Value::as_str)
			.unwrap_or("pure")
			.to_string();

		if !matches!(Kind.as_str(), "default" | "grammar" | "handler" | "pure")

		{
			return Err(format!("Shortcuts_Invalid:kind:{}", Kind));
		}

		let Entries = Item
			.get("Entries")
			.and_then(Value::as_array)
			.ok_or_else(|| "Shortcuts_Invalid:Entries".to_string())?;

		for Entry in Entries {
			let Args = Text_Field(Entry, "Args", "Shortcuts_Invalid")?;

			if Args.is_empty() {
				continue;
			}

			Rows.push(ShortcutRow {
				Args,

				Kind:Kind.clone(),

				Provider:Provider.clone(),

				Result:Text_Field(Entry, "Result", "Shortcuts_Invalid")?,

				Surface:Surface.clone(),
			});
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Surface
			.cmp(&Right.Surface)
			.then_with(|| Left.Args.cmp(&Right.Args))
			.then_with(|| Left.Result.cmp(&Right.Result))
			.then_with(|| Left.Kind.cmp(&Right.Kind))
			.then_with(|| Left.Provider.cmp(&Right.Provider))
	});

	Rows.dedup_by(|Left, Right| {
		Left.Surface == Right.Surface
			&& Left.Args == Right.Args
			&& Left.Result == Right.Result
			&& Left.Kind == Right.Kind
			&& Left.Provider == Right.Provider
	});

	Ok(Some(Rows))
}

/// Renders `Configuration/Generated/Shortcuts.ts`.
fn Shortcuts_Source(Rows:&[ShortcutRow]) -> String {

	let RowItems:Vec<String> = Rows
		.iter()
		.map(|Row| {
			Row_Literal(&[
				("args", Hosted::TS::Quote::Fn(&Row.Args)),

				("kind", Hosted::TS::Quote::Fn(&Row.Kind)),

				("provider", Hosted::TS::Quote::Fn(&Row.Provider)),

				("result", Hosted::TS::Quote::Fn(&Row.Result)),

				("surface", Hosted::TS::Quote::Fn(&Row.Surface)),
			])
		})
		.collect();

	let Table_Text = Hosted::TS::Const_Satisfies::Fn(
		&Hosted::TS::Array::Fn(&RowItems),

		"readonly ShortcutRow[]",
	);

	let Surfaces_Text = Hosted::TS::Invoke_Function::Fn(
		"Array.from",

		&Hosted::TS::New::Fn(
			"Set",

			&Hosted::TS::Invoke_Function::Fn(
				&Hosted::TS::Member::Fn("SHORTCUT_TABLE", "map"),

				&Hosted::TS::Arrow::Fn(
					None,

					&["Row".to_string()],

					None,

					&Hosted::TS::Member::Fn("Row", "surface"),
				),
			),
		),
	);

	Hosted::Template::Apply::Fn(
		Shortcuts_Template,

		&[("__TABLE__", &Table_Text), ("__SURFACES__", &Surfaces_Text)],
	)
}

/// Reads and validates `<WaterDir>/UI.json` into sorted scenario rows.
fn UI_Rows(WaterDir:&Path) -> Result<Option<UI>, String> {

	let Some(Value) = Read_Optional(WaterDir, "UI.json", "UI_Invalid")? else {
		return Ok(None);
	};

	let List = Value
		.get("scenarios")
		.and_then(Value::as_array)
		.ok_or_else(|| "UI_Invalid:scenarios".to_string())?;

	let mut Rows = Vec::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Item in List {
		let ID = Text_Field(Item, "Id", "UI_Invalid")?;

		if ID.is_empty() {
			return Err("UI_Invalid:empty_id".into());
		}

		let Kind = Text_Field(Item, "Kind", "UI_Invalid")?;

		if !matches!(Kind.as_str(), "command" | "menu" | "view") {
			return Err(format!("UI_Invalid:kind:{}", Kind));
		}

		let Command = Text_Field(Item, "Command", "UI_Invalid")?;

		if Command.is_empty() {
			return Err(format!("UI_Invalid:command:{}", ID));
		}

		let Container = Optional_Text(Item, "Container", "UI_Invalid")?;

		let Menu = Optional_Text(Item, "Menu", "UI_Invalid")?;

		let Title = Optional_Text(Item, "Title", "UI_Invalid")?;

		let View = Optional_Text(Item, "View", "UI_Invalid")?;

		if !Seen.insert(ID.clone()) {
			return Err(format!("UI_Invalid:duplicate:{}", ID));
		}

		Rows.push(UIRow { Command, Container, ID, Kind, Menu, Title, View });
	}

	Rows.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Ok(Some(UI { Rows }))
}

/// Renders `Configuration/Generated/UI.ts`.
fn UI_Source(UI:&UI) -> String {

	let Entries:Vec<String> = UI
		.Rows
		.iter()
		.map(|Row| {
			let mut Fields:Vec<(&str, String)> =
				vec![("command", Hosted::TS::Quote::Fn(&Row.Command))];

			if let Some(Container) = &Row.Container {
				Fields.push(("container", Hosted::TS::Quote::Fn(Container)));
			}

			Fields.push(("id", Hosted::TS::Quote::Fn(&Row.ID)));

			Fields.push(("kind", Hosted::TS::Quote::Fn(&Row.Kind)));

			if let Some(Menu) = &Row.Menu {
				Fields.push(("menu", Hosted::TS::Quote::Fn(Menu)));
			}

			if let Some(Title) = &Row.Title {
				Fields.push(("title", Hosted::TS::Quote::Fn(Title)));
			}

			if let Some(View) = &Row.View {
				Fields.push(("view", Hosted::TS::Quote::Fn(View)));
			}

			Row_Literal(&Fields)
		})
		.collect();

	let Commands = UI.Rows.iter().filter(|Row| Row.Kind == "command").count();

	let Menus = UI.Rows.iter().filter(|Row| Row.Kind == "menu").count();

	let Views = UI.Rows.iter().filter(|Row| Row.Kind == "view").count();

	let Counts = Row_Literal(&[
		("commands", Hosted::TS::Number::Fn(Commands)),

		("menus", Hosted::TS::Number::Fn(Menus)),

		("scenarios", Hosted::TS::Number::Fn(UI.Rows.len())),

		("views", Hosted::TS::Number::Fn(Views)),
	]);

	let Table_Text = Hosted::TS::Const_Satisfies::Fn(
		&Hosted::TS::Array::Fn(&Entries),

		"readonly UIRow[]",
	);

	let Counts_Text = Hosted::TS::As::Fn(&Counts, "const");

	let Map_Type = Hosted::TS::Generic::Fn(
		"Readonly",

		&[Hosted::TS::Generic::Fn(
			"Record",

			&["string".to_string(), "UIRow".to_string()],
		)],
	);

	let Map_Expr = Hosted::TS::Invoke_Lines::Fn(
		"Object",

		"fromEntries",

		&[Hosted::TS::Invoke_Function::Fn(
			&Hosted::TS::Member::Fn("UI_SCENARIOS", "map"),

			&Hosted::TS::Arrow::Fn(
				None,

				&["Row".to_string()],

				None,

				&Hosted::TS::InlineArray::Fn(&[
					Hosted::TS::Member::Fn("Row", "id"),

					"Row".to_string(),
				]),
			),
		)],
	);

	let Map_Text = Hosted::TS::As::Fn(
		&Hosted::TS::As::Fn(&Map_Expr, "unknown"),

		&Map_Type,
	);

	Hosted::Template::Apply::Fn(
		UI_Template,

		&[
			("__TABLE__", &Table_Text),

			("__COUNTS__", &Counts_Text),

			("__MAP__", &Map_Text),
		],
	)
}

/// Reads and validates `<WaterDir>/Protocol.json` into shapes and counts.
fn Protocol_Rows(WaterDir:&Path) -> Result<Option<Protocol>, String> {

	let Some(Value) =
		Read_Optional(WaterDir, "Protocol.json", "Protocol_Invalid")?
	else {
		return Ok(None);
	};

	let Methods = Value
		.get("shapeMethods")
		.and_then(Value::as_object)
		.ok_or_else(|| "Protocol_Invalid:shapeMethods".to_string())?;

	let mut Shapes = Vec::new();

	let mut Total = 0usize;

	for (Name, List) in Methods.iter() {
		if Name.is_empty() {
			return Err("Protocol_Invalid:empty_shape".into());
		}

		let Items = List
			.as_array()
			.ok_or_else(|| format!("Protocol_Invalid:methods:{}", Name))?;

		let mut Seen:BBTreeSet<String> = BBTreeSet::new();

		let mut Names = Vec::new();

		for Item in Items {
			let Method = Item
				.as_str()
				.map(str::to_string)
				.ok_or_else(|| format!("Protocol_Invalid:method:{}", Name))?;

			if Method.is_empty() {
				return Err(format!("Protocol_Invalid:empty_method:{}", Name));
			}

			if !Seen.insert(Method.clone()) {
				return Err(format!(
					"Protocol_Invalid:duplicate_method:{}:{}",

					Name, Method
				));
			}

			Names.push(Method);
		}

		Names.sort();

		Total += Names.len();

		Shapes.push(ProtocolShape { Methods:Names, Name:Name.clone() });
	}

	Shapes.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	let ShapeNames = match Value.get("shapeNames") {
		None => Shapes.len(),

		Some(Item) => {
			let List = Item
				.as_array()
				.ok_or_else(|| "Protocol_Invalid:shapeNames".to_string())?;

			for Name in List {
				if Name.as_str().map(str::is_empty).unwrap_or(true) {
					return Err("Protocol_Invalid:shapeNames".into());
				}
			}

			List.len()
		},
	};

	let Counts = ProtocolCounts {
		DollarMethods:Count_Field(&Value, "dollarMethods", "Protocol_Invalid")?
			.unwrap_or(Total),

		ProxyIdentifiers:Count_Field(
			&Value,

			"proxyIdentifiers",

			"Protocol_Invalid",
		)?
		.unwrap_or(0),

		RegisterMethods:Count_Field(
			&Value,

			"registerMethods",

			"Protocol_Invalid",
		)?
		.unwrap_or(0),

		ShapeMethods:Shapes.len(),

		ShapeNames,

		Shapes:Count_Field(&Value, "shapes", "Protocol_Invalid")?
			.unwrap_or(Shapes.len()),
	};

	Ok(Some(Protocol { Counts, Shapes }))
}

/// Renders `Configuration/Generated/Protocol.ts`.
fn Protocol_Source(Protocol:&Protocol) -> String {

	let ShapeEntries:Vec<String> = Protocol
		.Shapes
		.iter()
		.map(|Shape| {
			let Methods = Shape
				.Methods
				.iter()
				.map(|Method| Hosted::TS::Quote::Fn(Method))
				.collect::<Vec<_>>();

			Row_Literal(&[
				("methodCount", Hosted::TS::Number::Fn(Shape.Methods.len())),

				("methods", Hosted::TS::InlineArray::Fn(&Methods)),

				("name", Hosted::TS::Quote::Fn(&Shape.Name)),
			])
		})
		.collect();

	let MethodEntries:Vec<String> = Protocol
		.Shapes
		.iter()
		.flat_map(|Shape| {
			Shape.Methods.iter().map(move |Method| {
				Row_Literal(&[
					("method", Hosted::TS::Quote::Fn(Method)),

					("shape", Hosted::TS::Quote::Fn(&Shape.Name)),
				])
			})
		})
		.collect();

	let Counts = Row_Literal(&[
		(
			"dollarMethods",

			Hosted::TS::Number::Fn(Protocol.Counts.DollarMethods),
		),

		(
			"proxyIdentifiers",

			Hosted::TS::Number::Fn(Protocol.Counts.ProxyIdentifiers),
		),

		(
			"registerMethods",

			Hosted::TS::Number::Fn(Protocol.Counts.RegisterMethods),
		),

		("shapeMethods", Hosted::TS::Number::Fn(Protocol.Counts.ShapeMethods)),

		("shapeNames", Hosted::TS::Number::Fn(Protocol.Counts.ShapeNames)),

		("shapes", Hosted::TS::Number::Fn(Protocol.Counts.Shapes)),
	]);

	let Shapes_Text = Hosted::TS::Const_Satisfies::Fn(
		&Hosted::TS::Array::Fn(&ShapeEntries),

		"readonly ProtocolShapeRow[]",
	);

	let Methods_Text = Hosted::TS::Const_Satisfies::Fn(
		&Hosted::TS::Array::Fn(&MethodEntries),

		"readonly ProtocolMethodRow[]",
	);

	let Counts_Text = Hosted::TS::As::Fn(&Counts, "const");

	let Map_Type = Hosted::TS::Generic::Fn(
		"Readonly",

		&[Hosted::TS::Generic::Fn(
			"Record",

			&["ProtocolShapeName".to_string(), "ProtocolShapeRow".to_string()],
		)],
	);

	let Map_Expr = Hosted::TS::Invoke_Lines::Fn(
		"Object",

		"fromEntries",

		&[Hosted::TS::Invoke_Function::Fn(
			&Hosted::TS::Member::Fn("PROTOCOL_SHAPES", "map"),

			&Hosted::TS::Arrow::Fn(
				None,

				&["Row".to_string()],

				None,

				&Hosted::TS::InlineArray::Fn(&[
					Hosted::TS::Member::Fn("Row", "name"),

					"Row".to_string(),
				]),
			),
		)],
	);

	let Map_Text = Hosted::TS::As::Fn(
		&Hosted::TS::As::Fn(&Map_Expr, "unknown"),

		&Map_Type,
	);

	Hosted::Template::Apply::Fn(
		Protocol_Template,

		&[
			("__SHAPES__", &Shapes_Text),

			("__METHODS__", &Methods_Text),

			("__COUNTS__", &Counts_Text),

			("__MAP__", &Map_Text),
		],
	)
}

/// Reads every optional table artifact before any file is written.
pub fn Read(WaterDir:&Path) -> Result<Tables, String> {

	let Policy = Policy_Rows(WaterDir)?;

	let Shortcuts = Shortcut_Rows(WaterDir)?;

	let UI = UI_Rows(WaterDir)?;

	Ok(Tables { Policy, Protocol:Protocol_Rows(WaterDir)?, Shortcuts, UI })
}

/// Writes every present typed table and records its filename.
pub fn Write(
	Generated:&Path,

	Tables:&Tables,

	Emitted:&mut BBTreeSet<String>,
) -> Result<usize, String> {

	let mut Count = 0usize;

	if let Some(Rows) = &Tables.Policy {
		crate::Write::Fn(&Generated.join("Policy.ts"), &Policy_Source(Rows))?;

		Emitted.insert("Policy.ts".into());

		Count += 1;
	}

	if let Some(Protocol) = &Tables.Protocol {
		crate::Write::Fn(
			&Generated.join("Protocol.ts"),

			&Protocol_Source(Protocol),
		)?;

		Emitted.insert("Protocol.ts".into());

		Count += 1;
	}

	if let Some(Rows) = &Tables.Shortcuts {
		crate::Write::Fn(
			&Generated.join("Shortcuts.ts"),

			&Shortcuts_Source(Rows),
		)?;

		Emitted.insert("Shortcuts.ts".into());

		Count += 1;
	}

	if let Some(UI) = &Tables.UI {
		crate::Write::Fn(&Generated.join("UI.ts"), &UI_Source(UI))?;

		Emitted.insert("UI.ts".into());

		Count += 1;
	}

	Ok(Count)
}
