//! # Emit::RPC: Mountain and Vine RPC handler rows
//!
//! ## Contract
//!
//! - `Row`: one resolved `ExtHostRPC/<Shape>` surface row shared by the
//!   Mountain and Vine generators (`Surface`, `Shape`, `Side`, `Tile`, `Match`,
//!   `Provider`, `State`).
//! - `Side_Of(<Shape>) -> &'static str`: derives `MainThread` from a
//!   `MainThread*` shape, `ExtHost` from an `ExtHost*` or `IExtHost*` shape,
//!   and `Other` otherwise.
//! - `Digest(<Rows>) -> String`: deterministic SHA-256 hex digest over each
//!   row's `|`-joined fields in row order.
//! - `Protocol_Methods(<WaterDir>) -> Result<BBTreeMap<String, Vec<String>>,
//!   String>`: reads `<WaterDir>/Protocol.json` `shapeMethods`; an absent file
//!   yields an empty map and malformed JSON or `shapeMethods` refuses as
//!   `Protocol_Invalid:<reason>`.
//! - `Mountain_Source(<Rows>) -> Result<String, String>` and
//!   `Mountain_Source_With(<Rows>, <ShapeMethods>) -> Result<String, String>`:
//!   render the generated `RPC.rs` for Mountain under its fenced `.md` header
//!   asset (`RPC.md`), exposing the shape `Handler` table (`DIGEST`, `COUNT`,
//!   `HANDLERS`, `Find`, `Known`), the exact `ExtHostRPC/<Shape>/$<method>`
//!   `Method` table (`METHOD_DIGEST`, `METHOD_COUNT`, `METHODS`, `Find_Method`,
//!   `Method_Known`), the `MainThread*Shape` `Dispatch` table
//!   (`DISPATCH_DIGEST`, `DISPATCH_COUNT`, `DISPATCH`, `Find_Dispatch`,
//!   `Dispatch_Method`) and the `MainThread*Shape` `Gap` table (`GAP_DIGEST`,
//!   `GAP_COUNT`, `GAPS`, `Find_Gap`, `Gap_Shape`, `Gap_Known`) for resolved
//!   `MainThread*Shape` rows with no dispatch rows (`EmptyShapeMethods`,
//!   `MissingShapeMethods` or `NoDispatchRows`). Rows and methods are grouped
//!   with `Hosted::ExtHostRPC::Group::Fn` and sorted by `Surface`;
//!   `Mountain_Source` passes an empty shape-method map.
//! - `Vine_Source(<Rows>) -> Result<String, String>`: render Vine's generated
//!   `RPC.rs` under its fenced `Vine.md` header with the unchanged shape
//!   `Handler` table only.
//! - `Write_Vine(<Vine>, <Rows>) -> Result<usize, String>`: writes
//!   `<Vine>/Configuration/Generated/RPC.rs` and `Module.rs` and returns the
//!   number of files written.
//! - Refuses generated source that does not parse as Rust (mechanism: `Result`
//!   from `Code::Pretty`/`syn`).
//!
//! ## Limits
//!
//! - Rows are supplied by `Emit::Fn` from the resolved surface table; this
//!   module never reads `Map/Mountain.json` or `Dictionary.json` itself.
//! - Method rows are emitted only for shapes present in the resolved rows
//!   (shape rows or explicit `ExtHostRPC/<Shape>/$<method>` rows); shape
//!   methods for other shapes are ignored.
//! - Dispatch rows cover only `MainThread*Shape` methods; method rows carry
//!   shape dispatch metadata, not a handler implementation.
//! - Vine output is a row/lookup scaffold, not a protobuf message or tonic
//!   service definition.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;

/// Documented header for Mountain's generated `RPC.rs`.
const MOUNTAIN_HEADER:&str = include_str!("RPC.md");

/// Documented header for Vine's generated `RPC.rs`.
const VINE_HEADER:&str = include_str!("Vine.md");

/// Documented header for Vine's generated `Module.rs`.
const VINE_MODULE_HEADER:&str = include_str!("VineModule.md");

/// One resolved `ExtHostRPC/*` surface row shared by both Element trees.
#[derive(Clone)]
pub struct Row {

	/// Exact surface name (`ExtHostRPC/<Shape>`).
	pub Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	pub Shape:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub Side:String,

	/// Tile id.
	pub Tile:String,

	/// Match kind.
	pub Match:String,

	/// Dispatch provider.
	pub Provider:String,

	/// Row state.
	pub State:String,
}

/// Derives the side from a shape name prefix.
pub fn Side_Of(Shape:&str) -> &'static str {

	if Shape.starts_with("MainThread") {
		"MainThread"
	} else if Shape.starts_with("ExtHost") || Shape.starts_with("IExtHost") {
		"ExtHost"
	} else {
		"Other"
	}
}

/// Deterministic SHA-256 hex digest over the sorted rows.
pub fn Digest(Rows:&[Row]) -> String {

	let List = Rows
		.iter()
		.map(|Row| {
			format!(
				"{}|{}|{}|{}|{}|{}|{}",

				Row.Surface,

				Row.Shape,

				Row.Side,

				Row.Tile,

				Row.Match,

				Row.Provider,

				Row.State
			)
		})
		.collect::<Vec<_>>()
		.join("\n");

	Hosted::Digest::Bytes_Fn(List.as_bytes())
}

/// Reads `<WaterDir>/Protocol.json` `shapeMethods`; absent yields empty.
///
/// # Errors
///
/// Returns `Protocol_Invalid:<reason>` when the file is not valid JSON or
/// `shapeMethods` is not an object of string arrays.
pub fn Protocol_Methods(
	WaterDir:&Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {

	let Path = WaterDir.join("Protocol.json");

	let Some(Text) = Hosted::File::ReadOptional::Fn(&Path) else {
		return Ok(BBTreeMap::new());
	};

	let Value = Tabular::JSON::Parse(&Text)
		.map_err(|Error| format!("Protocol_Invalid:{}", Error))?;

	let Some(Shape_Methods) = Value.get("shapeMethods") else {
		return Ok(BBTreeMap::new());
	};

	let Some(Object) = Shape_Methods.as_object() else {
		return Err("Protocol_Invalid:shapeMethods".to_string());
	};

	let mut Out:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for (Shape, Methods) in Object {
		let Some(List) = Methods.as_array() else {
			return Err(format!("Protocol_Invalid:shapeMethods:{}", Shape));
		};

		let mut Names:Vec<String> = Vec::new();

		for Item in List {
			let Some(Name) = Item.as_str() else {
				return Err(format!("Protocol_Invalid:shapeMethods:{}", Shape));
			};

			Names.push(Name.to_string());
		}

		Out.insert(Shape.clone(), Names);
	}

	Ok(Out)
}

/// One resolved `ExtHostRPC/<Shape>/$<method>` row.
struct Method_Row {

	/// Exact method surface name.
	Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	Shape:String,

	/// Exact `$` method name.
	Method:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	Side:String,
}

/// One resolved `MainThread*Shape` dispatch row.
struct Dispatch_Row {

	/// Exact method surface name.
	Surface:String,

	/// `MainThread*Shape` interface name.
	Shape:String,

	/// Exact `$` method name.
	Method:String,
}

/// One explicit `MainThread*Shape` gap row with no dispatch rows.
struct Gap_Row {

	/// Exact shape surface name (`ExtHostRPC/<Shape>`).
	Surface:String,

	/// `MainThread*Shape` interface name.
	Shape:String,

	/// Explicit gap reason (`EmptyShapeMethods`, `MissingShapeMethods` or
	/// `NoDispatchRows`).
	Reason:String,
}

/// Collects method rows for resolved shapes from rows and `shapeMethods`.
fn Method_Rows(
	Rows:&[Row],

	Shape_Methods:&BBTreeMap<String, Vec<String>>,
) -> Vec<Method_Row> {

	let Grouped = Hosted::ExtHostRPC::Group::Fn(
		Rows.iter().map(|Row| Row.Surface.as_str()),
	);

	let mut By_Surface:BBTreeMap<String, Method_Row> = BBTreeMap::new();

	for (Shape, Explicit) in Grouped.iter() {
		let Side = Rows
			.iter()
			.find_map(|Row| {
				let (Row_Shape, Row_Method) =
					Hosted::ExtHostRPC::Split::Fn(&Row.Surface)?;

				if Row_Shape == *Shape && Row_Method.is_none() {
					Some(Row.Side.clone())
				} else {
					None
				}
			})
			.unwrap_or_else(|| Side_Of(Shape).to_string());

		let mut Names:BBTreeSet<String> = Explicit.iter().cloned().collect();

		for Name in Shape_Methods.get(Shape).into_iter().flatten() {
			if Name.starts_with('$') {
				Names.insert(Name.clone());
			}
		}

		for Name in Names {
			let Surface = format!("ExtHostRPC/{}/{}", Shape, Name);

			if Hosted::ExtHostRPC::Split::Fn(&Surface).is_none() {
				continue;
			}

			By_Surface.insert(
				Surface.clone(),

				Method_Row {
					Surface,
					Shape:Shape.clone(),
					Method:Name,
					Side:Side.clone(),
				},
			);
		}
	}

	By_Surface.into_iter().map(|(_, Row)| Row).collect()
}

/// Filters method rows to `MainThread*Shape` dispatch rows.
fn Dispatch_Rows(Methods:&[Method_Row]) -> Vec<Dispatch_Row> {

	Methods
		.iter()
		.filter(|Row| Row.Shape.starts_with("MainThread"))
		.map(|Row| {
			Dispatch_Row {
				Surface:Row.Surface.clone(),
				Shape:Row.Shape.clone(),
				Method:Row.Method.clone(),
			}
		})
		.collect()
}

/// Collects explicit gap rows for resolved `MainThread*Shape` rows that have
/// no dispatch rows.
fn Gap_Rows(
	Rows:&[Row],

	Shape_Methods:&BBTreeMap<String, Vec<String>>,

	Dispatch:&[Dispatch_Row],
) -> Vec<Gap_Row> {

	let Dispatched:BBTreeSet<&str> =
		Dispatch.iter().map(|Row| Row.Shape.as_str()).collect();

	let mut By_Surface:BBTreeMap<String, Gap_Row> = BBTreeMap::new();

	for Row in Rows {
		let Some((Shape, Method)) = Hosted::ExtHostRPC::Split::Fn(&Row.Surface)

		else {
			continue;
		};

		if Method.is_some()

			|| !Shape.starts_with("MainThread")

			|| Dispatched.contains(Shape.as_str())

		{
			continue;
		}

		let Reason = match Shape_Methods.get(&Shape) {
			None => "MissingShapeMethods",

			Some(Methods) if Methods.is_empty() => "EmptyShapeMethods",

			Some(_) => "NoDispatchRows",
		};

		By_Surface.insert(
			Row.Surface.clone(),

			Gap_Row {
				Surface:Row.Surface.clone(),
				Shape,
				Reason:Reason.to_string(),
			},
		);
	}

	By_Surface.into_iter().map(|(_, Row)| Row).collect()
}

/// Deterministic SHA-256 hex digest over the method rows.
fn Method_Digest(Rows:&[Method_Row]) -> String {

	let List = Rows
		.iter()
		.map(|Row| {
			format!("{}|{}|{}|{}", Row.Surface, Row.Shape, Row.Method, Row.Side)
		})
		.collect::<Vec<_>>()
		.join("\n");

	Hosted::Digest::Bytes_Fn(List.as_bytes())
}

/// Deterministic SHA-256 hex digest over the dispatch rows.
fn Dispatch_Digest(Rows:&[Dispatch_Row]) -> String {

	let List = Rows
		.iter()
		.map(|Row| format!("{}|{}|{}", Row.Surface, Row.Shape, Row.Method))
		.collect::<Vec<_>>()
		.join("\n");

	Hosted::Digest::Bytes_Fn(List.as_bytes())
}

/// Deterministic SHA-256 hex digest over the gap rows.
fn Gap_Digest(Rows:&[Gap_Row]) -> String {

	let List = Rows
		.iter()
		.map(|Row| format!("{}|{}|{}", Row.Surface, Row.Shape, Row.Reason))
		.collect::<Vec<_>>()
		.join("\n");

	Hosted::Digest::Bytes_Fn(List.as_bytes())
}

/// Builds the shape `Handler` table tokens shared by Mountain and Vine.
fn Shape_Tokens(Rows:&[Row]) -> TokenStream {

	let Digest = Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Side, Tile, Match, Provider, State) = (
				&Row.Surface,

				&Row.Shape,

				&Row.Side,

				&Row.Tile,

				&Row.Match,

				&Row.Provider,

				&Row.State,
			);

			quote! {
				Handler {
					Surface: #Surface,
					Shape: #Shape,
					Side: #Side,
					Tile: #Tile,
					Match: #Match,
					Provider: #Provider,
					State: #State,
				}
			}
		})
		.collect();

	quote! {
		/// One generated RPC handler row for an `ExtHostRPC/<Shape>` surface.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Handler {
			/// Exact surface name.
			pub Surface:&'static str,

			/// Shape segment after `ExtHostRPC/`.
			pub Shape:&'static str,

			/// Derived side (`MainThread`, `ExtHost` or `Other`).
			pub Side:&'static str,

			/// Tile id.
			pub Tile:&'static str,

			/// Match kind.
			pub Match:&'static str,

			/// Dispatch provider.
			pub Provider:&'static str,

			/// Row state (`Generated` or `Override`).
			pub State:&'static str,
		}

		/// Deterministic digest over the handler rows.
		pub const DIGEST:&str = #Digest;

		/// Number of generated RPC handler rows.
		pub const COUNT:usize = #Count;

		/// Generated RPC handler rows, sorted by `Surface`.
		pub const HANDLERS:&[Handler] = &[
			#(#Entries),*
		];

		/// Find the row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find(Surface:&str) -> Option<&'static Handler> {
			HANDLERS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Whether a row exists for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Known(Surface:&str) -> bool {
			HANDLERS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

/// Builds the method `Method` table tokens for Mountain.
fn Method_Tokens(Rows:&[Method_Row]) -> TokenStream {

	let Digest = Method_Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Method_Name, Side) =
				(&Row.Surface, &Row.Shape, &Row.Method, &Row.Side);

			quote! {
				Method {
					Surface: #Surface,
					Shape: #Shape,
					Method: #Method_Name,
					Side: #Side,
				}
			}
		})
		.collect();

	quote! {
		/// One generated RPC method row for an
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Method {
			/// Exact method surface name.
			pub Surface:&'static str,

			/// Shape segment after `ExtHostRPC/`.
			pub Shape:&'static str,

			/// Exact `$` method name.
			pub Method:&'static str,

			/// Derived side (`MainThread`, `ExtHost` or `Other`).
			pub Side:&'static str,
		}

		/// Deterministic digest over the method rows.
		pub const METHOD_DIGEST:&str = #Digest;

		/// Number of generated RPC method rows.
		pub const METHOD_COUNT:usize = #Count;

		/// Generated RPC method rows, sorted by `Surface`.
		pub const METHODS:&[Method] = &[
			#(#Entries),*
		];

		/// Find the row for an exact `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Method(Surface:&str) -> Option<&'static Method> {
			METHODS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Whether a row exists for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Method_Known(Surface:&str) -> bool {
			METHODS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

/// Builds the `MainThread*Shape` dispatch table tokens for Mountain.
fn Dispatch_Tokens(Rows:&[Dispatch_Row]) -> TokenStream {

	let Digest = Dispatch_Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Method_Name) =
				(&Row.Surface, &Row.Shape, &Row.Method);

			quote! {
				Dispatch {
					Surface: #Surface,
					Shape: #Shape,
					Method: #Method_Name,
				}
			}
		})
		.collect();

	quote! {
		/// One generated `MainThread*Shape` dispatch row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Dispatch {
			/// Exact method surface name.
			pub Surface:&'static str,

			/// `MainThread*Shape` interface name.
			pub Shape:&'static str,

			/// Exact `$` method name.
			pub Method:&'static str,
		}

		/// Deterministic digest over the dispatch rows.
		pub const DISPATCH_DIGEST:&str = #Digest;

		/// Number of generated `MainThread*Shape` dispatch rows.
		pub const DISPATCH_COUNT:usize = #Count;

		/// Generated `MainThread*Shape` dispatch rows, sorted by `Surface`.
		pub const DISPATCH:&[Dispatch] = &[
			#(#Entries),*
		];

		/// Find the dispatch row for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Dispatch(Surface:&str) -> Option<&'static Dispatch> {
			DISPATCH.iter().find(|Each| Each.Surface == Surface)
		}

		/// Find the dispatch row for a `MainThread*Shape` method pair.
		pub fn Dispatch_Method(
			Shape:&str,

			Method:&str,
		) -> Option<&'static Dispatch> {
			DISPATCH
				.iter()
				.find(|Each| Each.Shape == Shape && Each.Method == Method)
		}
	}
}

/// Builds the explicit `MainThread*Shape` gap table tokens for Mountain.
fn Gap_Tokens(Rows:&[Gap_Row]) -> TokenStream {

	let Digest = Gap_Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Reason) =
				(&Row.Surface, &Row.Shape, &Row.Reason);

			quote! {
				Gap {
					Surface: #Surface,
					Shape: #Shape,
					Reason: #Reason,
				}
			}
		})
		.collect();

	quote! {
		/// One generated `MainThread*Shape` gap row for a resolved shape with
		/// no dispatch rows.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Gap {
			/// Exact shape surface name.
			pub Surface:&'static str,

			/// `MainThread*Shape` interface name.
			pub Shape:&'static str,

			/// Explicit gap reason (`EmptyShapeMethods`,
			/// `MissingShapeMethods` or `NoDispatchRows`).
			pub Reason:&'static str,
		}

		/// Deterministic digest over the gap rows.
		pub const GAP_DIGEST:&str = #Digest;

		/// Number of generated `MainThread*Shape` gap rows.
		pub const GAP_COUNT:usize = #Count;

		/// Generated `MainThread*Shape` gap rows, sorted by `Surface`.
		pub const GAPS:&[Gap] = &[
			#(#Entries),*
		];

		/// Find the gap row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find_Gap(Surface:&str) -> Option<&'static Gap> {
			GAPS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Find the gap row for a `MainThread*Shape` interface name.
		pub fn Gap_Shape(Shape:&str) -> Option<&'static Gap> {
			GAPS.iter().find(|Each| Each.Shape == Shape)
		}

		/// Whether a gap row exists for an exact `ExtHostRPC/<Shape>`
		/// surface.
		pub fn Gap_Known(Surface:&str) -> bool {
			GAPS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

/// Renders the generated `RPC.rs` for one Element under its header asset.
fn Source(Rows:&[Row], Header_Asset:&str) -> Result<String, String> {

	let Header = Hosted::Markdown::FenceBody::Fn(Header_Asset);

	Ok(Hosted::Code::Pretty::Fn(Shape_Tokens(Rows), &Header))
}

/// Renders Mountain's `Configuration/Generated/RPC.rs` with an empty
/// shape-method map.
pub fn Mountain_Source(Rows:&[Row]) -> Result<String, String> {

	let Shape_Methods:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	Mountain_Source_With(Rows, &Shape_Methods)
}

/// Renders Mountain's `Configuration/Generated/RPC.rs` with shape methods.
pub fn Mountain_Source_With(
	Rows:&[Row],

	Shape_Methods:&BBTreeMap<String, Vec<String>>,
) -> Result<String, String> {

	let Header = Hosted::Markdown::FenceBody::Fn(MOUNTAIN_HEADER);

	let Shape = Shape_Tokens(Rows);

	let Methods = Method_Rows(Rows, Shape_Methods);

	let Dispatch = Dispatch_Rows(&Methods);

	let Gaps = Gap_Rows(Rows, Shape_Methods, &Dispatch);

	let Method_Table = Method_Tokens(&Methods);

	let Dispatch_Table = Dispatch_Tokens(&Dispatch);

	let Gap_Table = Gap_Tokens(&Gaps);

	Ok(Hosted::Code::Pretty::Fn(
		quote! {
			#Shape
			#Method_Table
			#Dispatch_Table
			#Gap_Table
		},

		&Header,
	))
}

/// Renders Vine's `Configuration/Generated/RPC.rs`.
pub fn Vine_Source(Rows:&[Row]) -> Result<String, String> {

	Source(Rows, VINE_HEADER)
}

/// Renders Vine's `Configuration/Generated/Module.rs`.
pub fn Vine_Module_Source() -> String {

	let Header = Hosted::Markdown::FenceBody::Fn(VINE_MODULE_HEADER);

	Hosted::Code::Pretty::Fn(
		quote! {
			/// Generated RPC handler rows for the `ExtHostRPC/*` surfaces.
			#[path = "RPC.rs"]
			pub mod RPC;
		},

		&Header,
	)
}

/// Writes Vine's generated RPC tree and returns the number of files written.
pub fn Write_Vine(Vine:&Path, Rows:&[Row]) -> Result<usize, String> {

	let Out = match crate::Tree::Generated(Vine, "Vine") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Vine".to_string()
			);
		},
	};

	Hosted::File::Ensure::Fn(&Out)?;

	crate::Write::Fn(&Out.join("RPC.rs"), &Vine_Source(Rows)?)?;

	crate::Write::Fn(&Out.join("Module.rs"), &Vine_Module_Source())?;

	Ok(2)
}
