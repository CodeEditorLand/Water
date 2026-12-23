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
//!   `Policy.ts`/`Shortcuts.ts`/`UI.ts`/`Protocol.ts` skeletons: the TypeScript
//!   machine parses each authored skeleton with OXC, replaces only the table
//!   initialiser with a typed `Model::Value`, renders it through OXC codegen
//!   and typechecks the result with tsrs; records each emitted filename in
//!   `Emitted`, and returns the file count.
//! - `MUST` refuse malformed artifacts before writing any table
//!   (`Policy_Invalid`, `Shortcuts_Invalid`, `UI_Invalid`, `Protocol_Invalid`).
//! - `MUST` sort every table deterministically and keep duplicate keys out.
//!
//! ## Limits
//!
//! - Emits only tables whose source JSON exists; stale cleanup belongs to the
//!   caller's manifest.
//! - Does not render the derived lookup expressions (`POLICY_SURFACES`,
//!   `POLICY_BY_SURFACE`, `SHORTCUT_SURFACES`, `UI_BY_ID`,
//!   `PROTOCOL_SHAPE_BY_NAME`): they are authored in the skeleton so the
//!   machine only patches the data initialisers.
//! - The Element's own `tsconfig.check` still verifies the whole generated
//!   tree.
//!
//! Because: the per-Element surface tree carries one typed row per Water
//! ledger surface so consumers never parse Water's JSON at runtime.

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

/// Authored `Policy.ts` skeleton the TypeScript machine patches; `include_str!`
/// tracks it so cargo rebuilds when it changes.
const Policy_Skeleton:&str = include_str!("Policy.ts");

/// Authored `Shortcuts.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
const Shortcuts_Skeleton:&str = include_str!("Shortcuts.ts");

/// Authored `UI.ts` skeleton the TypeScript machine patches; `include_str!`
/// tracks it so cargo rebuilds when it changes.
const UI_Skeleton:&str = include_str!("UI.ts");

/// Authored `Protocol.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
const Protocol_Skeleton:&str = include_str!("Protocol.ts");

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

/// Composes one policy row as a typed inline object value.
fn Policy_Value(Row:&PolicyRow) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::InlineObject(vec![
		("channel".to_string(), Value::String(Row.Channel.clone())),
		("effect".to_string(), Value::String(Row.Effect.clone())),
		("skip".to_string(), Value::Bool(Row.Skip)),
		("strategy".to_string(), Value::String(Row.Strategy.clone())),
		("surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

/// Renders `Configuration/Generated/Policy.ts` through the TypeScript machine.
fn Policy_Source(Rows:&[PolicyRow]) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type, Value};

	let RowItems:Vec<Value> = Rows.iter().map(Policy_Value).collect();

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(RowItems)))),
		Type::ReadonlyArray(Box::new(Type::Named("PolicyRow".to_string()))),
	);

	let Patches:[(String, Value); 1] = [("POLICY_TABLE".to_string(), Table)];

	Machine::Run(Policy_Skeleton, &Patches)
		.map_err(|Error| format!("Policy.ts:{}", Error))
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

/// Composes one shortcut entry row as a typed inline object value.
fn Shortcut_Value(Row:&ShortcutRow) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::InlineObject(vec![
		("args".to_string(), Value::String(Row.Args.clone())),
		("kind".to_string(), Value::String(Row.Kind.clone())),
		("provider".to_string(), Value::String(Row.Provider.clone())),
		("result".to_string(), Value::String(Row.Result.clone())),
		("surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

/// Renders `Configuration/Generated/Shortcuts.ts` through the TypeScript
/// machine.
fn Shortcuts_Source(Rows:&[ShortcutRow]) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type, Value};

	let RowItems:Vec<Value> = Rows.iter().map(Shortcut_Value).collect();

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(RowItems)))),
		Type::ReadonlyArray(Box::new(Type::Named("ShortcutRow".to_string()))),
	);

	let Patches:[(String, Value); 1] = [("SHORTCUT_TABLE".to_string(), Table)];

	Machine::Run(Shortcuts_Skeleton, &Patches)
		.map_err(|Error| format!("Shortcuts.ts:{}", Error))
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

/// Composes one UI scenario row as a typed inline object value.
fn UI_Value(Row:&UIRow) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	let mut Fields:Vec<(String, Value)> =
		vec![("command".to_string(), Value::String(Row.Command.clone()))];

	if let Some(Container) = &Row.Container {
		Fields
			.push(("container".to_string(), Value::String(Container.clone())));
	}

	Fields.push(("id".to_string(), Value::String(Row.ID.clone())));

	Fields.push(("kind".to_string(), Value::String(Row.Kind.clone())));

	if let Some(Menu) = &Row.Menu {
		Fields.push(("menu".to_string(), Value::String(Menu.clone())));
	}

	if let Some(Title) = &Row.Title {
		Fields.push(("title".to_string(), Value::String(Title.clone())));
	}

	if let Some(View) = &Row.View {
		Fields.push(("view".to_string(), Value::String(View.clone())));
	}

	// UI rows carry optional `container`/`menu`/`title`/`view` members, so the
	// row uses the optional-key object variant the model exempts from the
	// cross-element key-set check.
	Value::InlineObject_Optional(Fields)
}

/// Renders `Configuration/Generated/UI.ts` through the TypeScript machine.
fn UI_Source(UI:&UI) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type, Value};

	let Entries:Vec<Value> = UI.Rows.iter().map(UI_Value).collect();

	let Commands = UI.Rows.iter().filter(|Row| Row.Kind == "command").count();

	let Menus = UI.Rows.iter().filter(|Row| Row.Kind == "menu").count();

	let Views = UI.Rows.iter().filter(|Row| Row.Kind == "view").count();

	let Counts = Value::InlineObject(vec![
		("commands".to_string(), Value::Number(Commands as f64)),
		("menus".to_string(), Value::Number(Menus as f64)),
		("scenarios".to_string(), Value::Number(UI.Rows.len() as f64)),
		("views".to_string(), Value::Number(Views as f64)),
	]);

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(Entries)))),
		Type::ReadonlyArray(Box::new(Type::Named("UIRow".to_string()))),
	);

	let Patches:[(String, Value); 2] = [
		("UI_SCENARIOS".to_string(), Table),
		("UI_COUNTS".to_string(), Value::AsConst(Box::new(Counts))),
	];

	Machine::Run(UI_Skeleton, &Patches)
		.map_err(|Error| format!("UI.ts:{}", Error))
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

/// Composes one protocol shape row as a typed inline object value.
fn Shape_Value(Shape:&ProtocolShape) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	let Methods:Vec<Value> = Shape
		.Methods
		.iter()
		.map(|Method| Value::String(Method.clone()))
		.collect();

	Value::InlineObject(vec![
		("methodCount".to_string(), Value::Number(Shape.Methods.len() as f64)),
		("methods".to_string(), Value::InlineArray(Methods)),
		("name".to_string(), Value::String(Shape.Name.clone())),
	])
}

/// Composes one protocol method row as a typed inline object value.
fn Method_Value(
	Shape:&str,

	Method:&str,
) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::InlineObject(vec![
		("method".to_string(), Value::String(Method.to_string())),
		("shape".to_string(), Value::String(Shape.to_string())),
	])
}

/// Renders `Configuration/Generated/Protocol.ts` through the TypeScript
/// machine.
fn Protocol_Source(Protocol:&Protocol) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type, Value};

	let ShapeEntries:Vec<Value> =
		Protocol.Shapes.iter().map(Shape_Value).collect();

	let MethodEntries:Vec<Value> = Protocol
		.Shapes
		.iter()
		.flat_map(|Shape| {
			Shape.Methods.iter().map(|Method| Method_Value(&Shape.Name, Method))
		})
		.collect();

	let Counts = Value::InlineObject(vec![
		(
			"dollarMethods".to_string(),
			Value::Number(Protocol.Counts.DollarMethods as f64),
		),
		(
			"proxyIdentifiers".to_string(),
			Value::Number(Protocol.Counts.ProxyIdentifiers as f64),
		),
		(
			"registerMethods".to_string(),
			Value::Number(Protocol.Counts.RegisterMethods as f64),
		),
		(
			"shapeMethods".to_string(),
			Value::Number(Protocol.Counts.ShapeMethods as f64),
		),
		(
			"shapeNames".to_string(),
			Value::Number(Protocol.Counts.ShapeNames as f64),
		),
		("shapes".to_string(), Value::Number(Protocol.Counts.Shapes as f64)),
	]);

	let Shapes = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(ShapeEntries)))),
		Type::ReadonlyArray(Box::new(Type::Named(
			"ProtocolShapeRow".to_string(),
		))),
	);

	let Methods = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(MethodEntries)))),
		Type::ReadonlyArray(Box::new(Type::Named(
			"ProtocolMethodRow".to_string(),
		))),
	);

	let Patches:[(String, Value); 3] = [
		("PROTOCOL_SHAPES".to_string(), Shapes),
		("PROTOCOL_METHODS".to_string(), Methods),
		("PROTOCOL_COUNTS".to_string(), Value::AsConst(Box::new(Counts))),
	];

	Machine::Run(Protocol_Skeleton, &Patches)
		.map_err(|Error| format!("Protocol.ts:{}", Error))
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
	let mut Outputs:Vec<(&str, String)> = Vec::new();

	if let Some(Rows) = &Tables.Policy {
		Outputs.push(("Policy.ts", Policy_Source(Rows)?));
	}

	if let Some(Protocol) = &Tables.Protocol {
		Outputs.push(("Protocol.ts", Protocol_Source(Protocol)?));
	}

	if let Some(Rows) = &Tables.Shortcuts {
		Outputs.push(("Shortcuts.ts", Shortcuts_Source(Rows)?));
	}

	if let Some(UI) = &Tables.UI {
		Outputs.push(("UI.ts", UI_Source(UI)?));
	}

	let mut Count = 0usize;

	for (Name, Text) in &Outputs {
		crate::Write::Fn(&Generated.join(*Name), Text)?;

		Emitted.insert((*Name).to_string());

		Count += 1;
	}

	Ok(Count)
}
