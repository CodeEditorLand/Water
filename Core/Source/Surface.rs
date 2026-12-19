//! # Core::Surface: the single surface identity owner
//!
//! ## Contract
//!
//! - `Declared(Model)`, `Callable(Model)`, `Fields(Model)` and `Symbols(Model)`
//!   derive exact schema surfaces: `Declared` is interface fields, interface
//!   methods and `Model.Methods`; `Callable` is interface and namespace
//!   methods; `Fields` is interface fields; `Symbols` adds interface names and
//!   method targets.
//! - `API(Model)` returns exported `Model.API` functions keyed
//!   `Namespace.Name`; `Declared_All(Model)` is `Declared` union `API`.
//! - `Dictionary(Value)` / `Dictionary_Checked(Value)` extract exact
//!   `dictionary.json` surfaces (`surfaces` array), deduplicated, sorted,
//!   non-empty.
//! - `Aliases(Model, Dictionary)` reports dictionary paths whose final `/`
//!   segment names a schema callable method; `Union_Declared` excludes those
//!   aliases while `Union_Declared_All` includes them.
//! - `Normalize(Name, Declared)` and `Normalize_Preferred(Name, Schema,
//!   Dictionary)` map one observed name 1:1 to an exact declared surface.
//! - `Ident_Valid(Name)` accepts only an ASCII alphabetic or `_` first char
//!   followed by ASCII alphanumerics or `_`; `Gate(Name, Model, Dictionary)`
//!   and `Gate_All(Surfaces, Model, Dictionary)` refuse unknown or
//!   non-identifier emitted names.
//! - `Metadata(Model)` maps schema-declared surfaces to `Meta` (interface
//!   fields as `Kind::Field`; methods fill `Kind::Callable` with the method
//!   namespace or interface name).
//! - `Union(Left, Right)` unions two surface sets.
//! - Refuses malformed dictionary JSON in `Dictionary_Checked` (missing
//!   `surfaces` array or a non-string entry; mechanism: `Result`).
//! - Refuses any unknown or non-Rust-identifier surface in `Gate` / `Gate_All`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Normalization matches exact names or final `/` segments only; it does no
//!   fuzzy or case-insensitive matching.
//! - `Dictionary` discards validation errors and returns an empty set.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use Schema::Schema::Model;

/// One shared surface identity row.
pub mod Entry;

/// Reads the shared identity table JSON.
pub mod Load;

/// Derives shared identity rows from schema and dictionary surfaces.
pub mod Rows;

/// Generates the shared Rust, TypeScript and JSON identity table.
pub mod Table;

/// A surface identity name (exact schema symbol or dictionary surface).
pub type Surface = String;

/// Whether a surface is callable or a registry field slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
	/// A callable method or exported API function.
	Callable,

	/// A non-callable registry field slot.
	Field,
}

impl Kind {
	/// Stable lowercase label for reports.
	pub fn As_Str(self) -> &'static str {
		match self {
			Kind::Callable => "callable",

			Kind::Field => "field",
		}
	}
}

/// Optional metadata used to fill a joined row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Meta {
	/// Callable or field.
	pub Kind:Kind,

	/// Owning interface or namespace name.
	pub Namespace:String,

	/// Leaf name.
	pub Name:String,
}

/// One deterministic surface row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row {
	/// Full surface identity.
	pub Surface:Surface,

	/// Optional owning tile.
	pub Tile:Option<String>,

	/// Callable or field.
	pub Kind:Kind,

	/// Owning interface or namespace name.
	pub Namespace:String,

	/// Leaf name.
	pub Name:String,

	/// Whether the surface was declared.
	pub Declared:bool,

	/// Whether the surface was observed.
	pub Observed:bool,
}

/// Declared surfaces: schema interface fields, interface methods and
/// `Model.Methods` namespace methods, deduplicated and sorted.
pub fn Declared(Model:&Model) -> BTreeSet<Surface> {
	let mut Out:BTreeSet<Surface> = BTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			Insert(&mut Out, &Field.Name);
		}

		for Method in Interface.Methods.iter() {
			Insert(&mut Out, &Method.Name);
		}
	}

	for Method in Model.Methods.iter() {
		Insert(&mut Out, &Method.Name);
	}

	Out
}

/// Schema callable methods: interface methods and namespace methods.
/// Interface fields are registry slots, not callable surfaces.
pub fn Callable(Model:&Model) -> BTreeSet<Surface> {
	let mut Out:BTreeSet<Surface> = BTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Method in Interface.Methods.iter() {
			Insert(&mut Out, &Method.Name);
		}
	}

	for Method in Model.Methods.iter() {
		Insert(&mut Out, &Method.Name);
	}

	Out
}

/// Schema interface fields (non-callable registry slots).
pub fn Fields(Model:&Model) -> BTreeSet<Surface> {
	let mut Out:BTreeSet<Surface> = BTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			Insert(&mut Out, &Field.Name);
		}
	}

	Out
}

/// Exported `Model.API` functions keyed `Namespace.Name` (callables outside
/// the language-feature ledger).
pub fn API(Model:&Model) -> BTreeSet<Surface> {
	let mut Out:BTreeSet<Surface> = BTreeSet::new();

	for Item in Model.API.iter() {
		if Item.Namespace.is_empty() || Item.Name.is_empty() {
			continue;
		}

		Out.insert(format!("{}.{}", Item.Namespace, Item.Name));
	}

	Out
}

/// Declared surfaces plus exported API functions.
pub fn Declared_All(Model:&Model) -> BTreeSet<Surface> {
	let mut Out = Declared(Model);

	Out.extend(API(Model));

	Out
}

/// Every exact name declared in the schema: the declared surfaces plus
/// interface names and method targets.
pub fn Symbols(Model:&Model) -> BTreeSet<Surface> {
	let mut Out = Declared(Model);

	for Interface in Model.Interfaces.iter() {
		Insert(&mut Out, &Interface.Name);

		for Method in Interface.Methods.iter() {
			for Target in Method.Target.iter() {
				Insert(&mut Out, Target);
			}
		}
	}

	for Method in Model.Methods.iter() {
		for Target in Method.Target.iter() {
			Insert(&mut Out, Target);
		}
	}

	Out
}

/// Dictionary surfaces from `dictionary.json` JSON (`surfaces` array),
/// deduplicated, sorted, non-empty.
pub fn Dictionary(Value:&Value) -> BTreeSet<Surface> {
	Dictionary_Checked(Value).unwrap_or_default()
}

/// Validated dictionary surfaces with canonical error text: a missing
/// `surfaces` array or a non-string entry refuses.
pub fn Dictionary_Checked(Value:&Value) -> Result<BTreeSet<Surface>, String> {
	let Items = Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| "missing `surfaces` array".to_string())?;

	let mut Out:BTreeSet<Surface> = BTreeSet::new();

	for Item in Items.iter() {
		let Name = Item
			.as_str()
			.ok_or_else(|| "`surfaces` entry is not a string".to_string())?;

		Insert(&mut Out, Name);
	}

	Ok(Out)
}

/// Dictionary surfaces that alias a schema callable method: a dictionary
/// surface with a `/` whose final `/`-separated segment names a schema
/// callable method is the same surface as that method.
pub fn Aliases(
	Model:&Model,

	Dictionary:&BTreeSet<Surface>,
) -> BTreeSet<Surface> {
	let Callables = Callable(Model);

	Dictionary
		.iter()
		.filter(|Name| {
			match Name.rsplit_once('/') {
				Some((_, Last)) => Callables.contains(Last),

				None => false,
			}
		})
		.cloned()
		.collect()
}

/// Union of two surface sets.
pub fn Union(
	Left:&BTreeSet<Surface>,

	Right:&BTreeSet<Surface>,
) -> BTreeSet<Surface> {
	let mut Out = Left.clone();

	Out.extend(Right.iter().cloned());

	Out
}

/// Declared surfaces for normalization: exact schema declared names union the
/// exact `dictionary.json` surfaces, deduplicated and sorted. Dictionary
/// surfaces aliasing a schema callable method are excluded.
pub fn Union_Declared(
	Model:&Model,

	Dictionary:&BTreeSet<Surface>,
) -> BTreeSet<Surface> {
	let Aliases = Aliases(Model, Dictionary);

	let mut Out = Declared(Model);

	Out.extend(
		Dictionary.iter().filter(|Name| !Aliases.contains(*Name)).cloned(),
	);

	Out
}

/// Declared surfaces union every dictionary surface (aliases included).
pub fn Union_Declared_All(
	Model:&Model,

	Dictionary:&BTreeSet<Surface>,
) -> BTreeSet<Surface> {
	Union(&Declared(Model), Dictionary)
}

/// Normalizes one observed `Port` 1:1 to an exact declared surface: the whole
/// port when it is declared, otherwise its final `/`-separated segment when
/// that is declared. Returns `None` otherwise (unmatched).
pub fn Normalize(Name:&str, Declared:&BTreeSet<Surface>) -> Option<Surface> {
	if Declared.contains(Name) {
		return Some(Name.to_string());
	}

	let Last = Name.rsplit('/').next()?;

	if Last != Name && Declared.contains(Last) {
		return Some(Last.to_string());
	}

	None
}

/// Normalizes one observed `Port` preferring schema-declared symbols over
/// dictionary-only surfaces: an exact schema symbol or final `/` segment equal
/// to a schema symbol wins, then the same match against dictionary surfaces.
/// Returns `None` otherwise (unmatched).
pub fn Normalize_Preferred(
	Name:&str,

	Schema:&BTreeSet<Surface>,

	Dictionary:&BTreeSet<Surface>,
) -> Option<Surface> {
	if let Some(Surface) = Normalize(Name, Schema) {
		return Some(Surface);
	}

	Normalize(Name, Dictionary)
}

/// Whether `Name` can be passed to `proc_macro2::Ident::new` without a panic.
pub fn Ident_Valid(Name:&str) -> bool {
	let mut Chars = Name.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')
				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}

/// Naming gate for one emitted identifier: it must be an exact schema symbol
/// or dictionary surface and a valid Rust identifier.
pub fn Gate(
	Name:&str,

	Model:&Model,

	Dictionary:&BTreeSet<Surface>,
) -> Result<(), String> {
	let Symbols = Symbols(Model);

	if !Symbols.contains(Name) && !Dictionary.contains(Name) {
		Err(format!("identifier `{Name}` is not a declared surface"))
	} else if !Ident_Valid(Name) {
		Err(format!("identifier `{Name}` is not a valid Rust identifier"))
	} else {
		Ok(())
	}
}

/// Naming gate for a set of emitted identifiers. Returns `Err` listing every
/// violation.
pub fn Gate_All(
	Surfaces:&BTreeSet<Surface>,

	Model:&Model,

	Dictionary:&BTreeSet<Surface>,
) -> Result<(), String> {
	let Symbols = Symbols(Model);

	let mut Violations:Vec<String> = Vec::new();

	for Surface in Surfaces.iter() {
		if !Symbols.contains(Surface) && !Dictionary.contains(Surface) {
			Violations.push(format!(
				"identifier `{Surface}` is not a declared surface"
			));
		} else if !Ident_Valid(Surface) {
			Violations.push(format!(
				"identifier `{Surface}` is not a valid Rust identifier"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
}

/// Metadata for schema-declared surfaces, used to fill joined rows.
pub fn Metadata(Model:&Model) -> BTreeMap<Surface, Meta> {
	let mut Out:BTreeMap<Surface, Meta> = BTreeMap::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			if Field.Name.is_empty() {
				continue;
			}

			Out.insert(
				Field.Name.clone(),
				Meta {
					Kind:Kind::Field,

					Namespace:Interface.Name.clone(),

					Name:Field.Name.clone(),
				},
			);
		}

		for Method in Interface.Methods.iter() {
			if Method.Name.is_empty() {
				continue;
			}

			let Namespace = if Method.Namespace.is_empty() {
				Interface.Name.clone()
			} else {
				Method.Namespace.clone()
			};

			Out.entry(Method.Name.clone()).or_insert_with(|| {
				Meta {
					Kind:Kind::Callable,

					Namespace,

					Name:Method.Name.clone(),
				}
			});
		}
	}

	for Method in Model.Methods.iter() {
		if Method.Name.is_empty() {
			continue;
		}

		Out.entry(Method.Name.clone()).or_insert_with(|| {
			Meta {
				Kind:Kind::Callable,

				Namespace:Method.Namespace.clone(),

				Name:Method.Name.clone(),
			}
		});
	}

	Out
}

/// Inserts a non-empty exact name verbatim.
fn Insert(Set:&mut BTreeSet<Surface>, Name:&str) {
	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}
