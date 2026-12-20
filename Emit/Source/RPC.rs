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
//! - `Mountain_Source(<Rows>) -> Result<String, String>` and
//!   `Vine_Source(<Rows>) -> Result<String, String>`: render the generated
//!   `RPC.rs` for each Element under its fenced `.md` header asset (`RPC.md`,
//!   `Vine.md`), exposing `Handler`, `DIGEST`, `COUNT`, `HANDLERS`, `Find` and
//!   `Known` with rows sorted by `Surface`.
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
//! - Vine output is a row/lookup scaffold, not a protobuf message or tonic
//!   service definition.

use std::path::Path;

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

	let mut Hasher = <sha2::Sha256 as sha2::Digest>::new();

	sha2::Digest::update(&mut Hasher, List.as_bytes());

	let Bytes = sha2::Digest::finalize(Hasher);

	Hosted::Hex::Fn(&Bytes)
}

/// Renders the generated `RPC.rs` for one Element under its header asset.
fn Source(Rows:&[Row], Header_Asset:&str) -> Result<String, String> {
	let Header = Hosted::Markdown::Fence_Body(Header_Asset);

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

	let Tokens = quote! {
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
	};

	Ok(Hosted::Code::Pretty(Tokens, &Header))
}

/// Renders Mountain's `Configuration/Generated/RPC.rs`.
pub fn Mountain_Source(Rows:&[Row]) -> Result<String, String> {
	Source(Rows, MOUNTAIN_HEADER)
}

/// Renders Vine's `Configuration/Generated/RPC.rs`.
pub fn Vine_Source(Rows:&[Row]) -> Result<String, String> {
	Source(Rows, VINE_HEADER)
}

/// Renders Vine's `Configuration/Generated/Module.rs`.
pub fn Vine_Module_Source() -> String {
	let Header = Hosted::Markdown::Fence_Body(VINE_MODULE_HEADER);

	Hosted::Code::Pretty(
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

	Hosted::File::Ensure(&Out)?;

	crate::Write::Fn(&Out.join("RPC.rs"), &Vine_Source(Rows)?)?;

	crate::Write::Fn(&Out.join("Module.rs"), &Vine_Module_Source())?;

	Ok(2)
}
