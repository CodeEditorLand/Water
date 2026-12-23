//! # Emit::Emit: write Mountain's Generated tree from the name map
//!
//! ## Contract
//!
//! - `Fn(Mountain:&Path, WaterDir:&Path) -> Result<usize, String>`: reads
//!   `<WaterDir>/Map/Mountain.json`, writes
//!   `<Mountain>/Configuration/Generated/Water/` using `quote`/`proc-macro2`,
//!   and returns the number of files emitted.
//! - `MUST` emit `Surfaces.rs` (one `Row` and `SURFACES` table sorted by
//!   `Surface`, defaults `Provider = "Passthrough"` and `State =
//!   "ProductTile"`, plus the `NATIVE` handler table built from
//!   `<WaterDir>/Shortcuts.json`), `Contract.rs` (`Surface` trait and
//!   `Registry` dispatching on `Provider`/`State` and the `NATIVE` table), one
//!   `<Surface>.rs` default module per surface, `Module.rs` (`#[path]` index)
//!   and `Matrix.rs` (tile table).
//! - `MUST` emit `RPC.rs` when any resolved row is an `ExtHostRPC/<Shape>`
//!   surface: one `Handler` per row sorted by `Surface` with `Shape`, derived
//!   `Side`, `Tile`, `Match`, `Provider`, `State`, plus deterministic `DIGEST`,
//!   `COUNT`, `HANDLERS`, `Find` and `Known` under the fenced `RPC.md` header;
//!   one `Method` row per resolved shape `$` method from
//!   `<WaterDir>/Protocol.json` `shapeMethods` (absent yields none, malformed
//!   refuses as `Protocol_Invalid`) plus explicit method rows, sorted by
//!   `Surface` with `METHOD_DIGEST`/`METHOD_COUNT`/`METHODS`/`Find_Method`/
//!   `Method_Known`; one `Dispatch` row per `MainThread*Shape` method with
//!   `DISPATCH_DIGEST`/`DISPATCH_COUNT`/`DISPATCH`/`Find_Dispatch`/
//!   `Dispatch_Method`; one `Gap` row per resolved `MainThread*Shape` with no
//!   dispatch rows (`GAP_DIGEST`/`GAP_COUNT`/`GAPS`/`Find_Gap`/`Gap_Shape`/
//!   `Gap_Known`); and index `pub mod RPC;` in `Module.rs`.
//! - `MUST` emit the generator-emitted route summary manifest
//!   `Summary.json` into the resolved Water target directory when
//!   `RouteState.json` carries product/valid route rows: the route counts and
//!   the reverse artifact list derived from the reverse pass output under
//!   `WaterDir` (mechanism: `Summary::Reverse_Artifacts` + `Summary::Write`).
//!   This is a Water ledger, not a Mountain generated file, so it is not
//!   counted in the returned emitted file count or recorded in
//!   `.Water_Emit.json`.
//! - `MUST` write the sibling `<Mountain>/../Vine/Configuration/Generated/`
//!   `RPC.rs`, `Module.rs` and `Water.proto` from the same rows and digest when
//!   that Vine directory exists (mechanism: `Vine::Write_Vine`).
//! - `MUST` write the sibling
//!   `<Mountain>/../<Element>/Configuration/Generated/` typed `SurfaceTable.ts`
//!   and `Module.ts` from `<WaterDir>/SurfaceTable.json` for every Element in
//!   `SurfaceTree::Elements()` when that Element directory exists (mechanism:
//!   `SurfaceTree::Write_Element`). The list is empty at HEAD because `Wind`
//!   dropped its generated tree; no shared TS surface tree is emitted.
//! - `MUST` write the sibling `<Mountain>/../Cocoon/Configuration/Generated/`
//!   typed `MainContext.ts` (89 `MainContext` shapes, 565 methods, per-method
//!   `Relay`/`Upstream` classification, `DIGEST`) from
//!   `<WaterDir>/Protocol.json`, `Policy.json`, `Harness/Events.json` and
//!   `RouteState.json` (or `Target/RouteState.json`) when that Cocoon directory
//!   exists (mechanism: `Cocoon::Write_Cocoon`), and `MUST` include every
//!   Cocoon protocol surface in the pre-write `Gate::Require` set.
//! - `MUST` read `<WaterDir>/Shortcuts.json` when present and promote matching
//!   generated rows to `Provider = "Native"`; the `NATIVE` table records each
//!   promoted shortcut's `(Surface, Kind, Args, Result)` sorted by `Surface`
//!   then `Args`. Authored override rows never rewrite generated rows: the
//!   generated table stays `ProductTile` and override precedence is applied at
//!   runtime through the separate override mirror.
//! - `MUST` overlay `<WaterDir>/Generated/Water/**` into Mountain's
//!   `Generated/Water` tree, copy authored override `.rs` files from the
//!   resolved override source into `<Mountain>/Configuration/Override/Water/`,
//!   parse `Overrides.rs` from the resolved override source (`pub const
//!   OVERRIDES:&[Row] = &[...]`) with `syn`, validate every row surface against
//!   the dictionary, and emit the rows as the sorted
//!   `<Mountain>/Configuration/Override/Water/Surfaces.rs` mirror (`Row` +
//!   `SURFACES`, default `State = "Override"`), winning over generated rows at
//!   runtime under `Water_Override`.
//! - `MUST` emit the override `Module.rs` with `pub mod Surfaces;` plus one
//!   module per authored override `.rs` file, and emit the override `Matrix.rs`
//!   with one `(Tile, Surface, Match)` row per authored override file, whenever
//!   the override tree exists.
//! - `MUST` copy authored override `.rs` files (excluding `Module.rs`,
//!   `Matrix.rs`, `Overrides.rs`, `Surfaces.rs` and `.json`) and index every
//!   authored override `.rs` module present in the destination override tree
//!   (source-copied or pre-existing) in the override `Module.rs`/`Matrix.rs`;
//!   pre-existing authored files are never deleted.
//! - `MUST` write the sorted manifest `.Water_Emit.json` and delete stale files
//!   recorded in the previous manifest that are absent from the new set, while
//!   leaving non-manifest files alone; a recorded path is only removed when
//!   every host path component is normal (no `..`, root or drive prefix, and
//!   backslashes are separators on Windows).
//! - Refuses a missing map (`Map_Missing`) or missing/empty dictionary
//!   (`Dictionary_Missing`) (mechanism: `Result`).
//! - Refuses a map or override row whose candidate/surface is not in the
//!   dictionary (`Emit refused: Non_Schema_Surface:<name>`) before writing
//!   (mechanism: `Result`).
//! - Refuses a malformed authored `Overrides.rs` (`Override_Invalid:<reason>`),
//!   including a missing or duplicate `Surface`, an unknown `Provider` or a
//!   `State` other than `Override` (mechanism: `Result`).
//! - Refuses a malformed `<WaterDir>/Protocol.json`
//!   (`Protocol_Invalid:<reason>`) before writing (mechanism: `Result`).
//! - `Override_Root(<WaterDir>) -> PathBuf`: resolves the authored override
//!   source as `<WaterDir>/Override/Water` when that directory exists, else the
//!   sibling `<WaterDir>/../Override/Water` (the `Target` output layout beside
//!   the Water source tree), else the direct path.
//! - `MUST` read the R2P2 ledger at `<WaterDir>/RouteState.json` (or
//!   `<WaterDir>/Target/RouteState.json`) and gate every emitted row before
//!   writing Mountain, Vine or Cocoon generated trees (`Gate::Require`): every
//!   selected surface, every authored override row and, while
//!   `SurfaceTree::Elements()` is non-empty, every shared `SurfaceTable.json`
//!   surface and every shared policy/shortcut table surface is filtered to the
//!   ledger's `ProductTile` set, while every Cocoon protocol surface is
//!   requested unfiltered, then `MUST` be `ProductTile` with `Corroborated` and
//!   `Gate`; a missing ledger refuses as `RouteState_Missing`, an invalid one
//!   as `RouteState_Invalid:<reason>`, and any non-product requested surface as
//!   `Emit refused: Non_Product_Surface: total=<n> product=<n> refused=<n>
//!   sample=<first five sorted surfaces>`.
//!
//! ## Limits
//!
//! - Validation covers `candidate`, non-empty `surface` and override `Surface`;
//!   map rows with `match == "none"` or an empty candidate are skipped, not
//!   refused.
//! - Authored override rows are emitted only into
//!   `Configuration/Override/Water/Surfaces.rs`;
//!   `Configuration/Generated/Water/Surfaces.rs` keeps one `ProductTile` row
//!   per selected map row and never carries authored override state or provider
//!   reclassification.
//! - The product gate reads `RouteState.json` schema `RouteState/0.0.1`
//!   independently of `Flow::RouteState` (which depends on `Emit`); it never
//!   promotes rows. Emit filters source-derived rows to the ledger's
//!   `ProductTile` set so `DriverCandidate`, `Classified`, `Observed` and
//!   unobservable/policy-skipped surfaces are excluded from the product tree.
//! - Manifest cleanup never removes files not recorded in a previous manifest.
//! - The returned file count covers every generated-tree file, the emitted
//!   `Override/Water/Surfaces.rs` mirror, authored override copies and sibling
//!   Element trees; the override `Module.rs`, `Matrix.rs` and `README.md`
//!   index/docs writes are not counted.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

/// Manifest file recording the relative paths this generator emitted.
pub(crate) const MANIFEST:&str = ".Water_Emit.json";

/// One resolved surface row: a generated map row or an authored override row
/// emitted into the override mirror.
#[derive(Clone)]
struct RowData {
	/// Matched surface name.
	Surface:String,

	/// Tile id.
	Tile:String,

	/// Match kind.
	Match:String,

	/// Dispatch provider.
	Provider:String,

	/// Row state.
	State:String,
}

/// A row authored in `Override/Water/Overrides.rs`; absent fields inherit.
#[derive(Default)]
struct OverrideRow {
	/// Override surface (required).
	Surface:Option<String>,

	/// Optional tile id.
	Tile:Option<String>,

	/// Optional match kind.
	Match:Option<String>,

	/// Optional provider.
	Provider:Option<String>,

	/// Optional state.
	State:Option<String>,
}

/// One parity-proven shortcut row from `<WaterDir>/Shortcuts.json`.
#[derive(Default)]
struct ShortcutRow {
	/// Handler kind (`handler`, `grammar`, `default` or `pure`).
	Kind:String,

	/// Deterministic `(Args, Result)` pairs sorted by `Args` then `Result`.
	Entries:BBTreeSet<(String, String)>,
}

/// Renders the manifest JSON (sorted file list) deterministically.
pub(crate) fn Manifest_Text(Files:&BBTreeSet<String>) -> String {
	let Value = serde_json::json!({ "files": Files });

	let mut Out = serde_json::to_string_pretty(&Value)
		.unwrap_or_else(|_| String::from("{}"));

	Out.push('\n');

	Out
}

/// Reads the previous manifest's relative paths; empty when absent/malformed.
pub(crate) fn Previous_Manifest(Path:&std::path::Path) -> BBTreeSet<String> {
	let Some(Text) = Hosted::File::ReadOptional::Fn(Path) else {
		return BBTreeSet::new();
	};

	let Ok(Value) = Tabular::JSON::Parse(&Text) else {
		return BBTreeSet::new();
	};

	Tabular::JSON::Strings(&Value, "files").into_iter().collect()
}

/// Whether `Relative` is a safe in-tree relative path: every host path
/// component is normal, so `..`, an absolute path or a drive/UNC prefix is
/// refused. On Windows a backslash is a separator and is checked as one; on
/// POSIX it is an ordinary filename character.
pub(crate) fn Safe_Relative(Relative:&str) -> bool {
	!Relative.is_empty()
		&& std::path::Path::new(Relative)
			.components()
			.all(|Part| matches!(Part, std::path::Component::Normal(_)))
}

/// Resolves the authored override source: `<WaterDir>/Override/Water` when it
/// exists, else the sibling `<WaterDir>/../Override/Water` (the `Target`
/// output layout beside the Water source tree), else the direct path.
pub fn Override_Root(WaterDir:&std::path::Path) -> std::path::PathBuf {
	let Direct = WaterDir.join("Override").join("Water");

	if Direct.is_dir() {
		return Direct;
	}

	if let Some(Parent) = WaterDir.parent() {
		let Sibling = Parent.join("Override").join("Water");

		if Sibling.is_dir() {
			return Sibling;
		}
	}

	Direct
}

/// Remove stale files recorded in the previous manifest that are not in
/// `Emitted` and write the new manifest; never touches files that were not in
/// the manifest.
pub(crate) fn Write_Manifest(
	Out:&std::path::Path,

	Emitted:&BBTreeSet<String>,
) -> Result<(), String> {
	let ManifestPath = Out.join(MANIFEST);

	let Previous = Previous_Manifest(&ManifestPath);

	for Stale in Previous.iter() {
		if Emitted.contains(Stale) || !Safe_Relative(Stale) {
			continue;
		}

		let _ = std::fs::remove_file(Out.join(Stale));
	}

	crate::Write::Fn(&ManifestPath, &Manifest_Text(Emitted))
}

/// Extracts a string literal from an override row field expression.
fn Expr_String(Expr:&syn::Expr) -> Option<String> {
	match Expr {
		syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Value), .. }) => {
			Some(Value.value())
		},

		syn::Expr::Group(Group) => Expr_String(&Group.expr),

		_ => None,
	}
}

/// Parses `pub const OVERRIDES:&[Row] = &[Row { .. }, ..];` from authored
/// `Overrides.rs` with `syn`.
fn Parse_Overrides(Text:&str) -> Result<Vec<OverrideRow>, String> {
	let File = syn::parse_file(Text)
		.map_err(|Error| format!("Override_Invalid:{}", Error))?;

	let mut Rows = Vec::new();

	let mut Found = false;

	for Item in File.items {
		let syn::Item::Const(Const) = Item else {
			continue;
		};

		if Const.ident != "OVERRIDES" {
			continue;
		}

		Found = true;

		let Expr = match *Const.expr {
			syn::Expr::Reference(Reference) => *Reference.expr,

			Other => Other,
		};

		let syn::Expr::Array(Array) = Expr else {
			return Err("Override_Invalid:OVERRIDES_not_array".into());
		};

		for Elem in Array.elems {
			let syn::Expr::Struct(Struct) = Elem else {
				return Err("Override_Invalid:OVERRIDES_row_not_struct".into());
			};

			let mut Row = OverrideRow::default();

			for Field in Struct.fields {
				let syn::Member::Named(Name) = Field.member else {
					return Err(
						"Override_Invalid:OVERRIDES_field_unnamed".into()
					);
				};

				let Key = Name.to_string();

				let Value = Expr_String(&Field.expr)
					.ok_or_else(|| format!("Override_Invalid:{}", Key))?;

				match Key.as_str() {
					"Surface" => Row.Surface = Some(Value),

					"Tile" => Row.Tile = Some(Value),

					"Match" => Row.Match = Some(Value),

					"Provider" => Row.Provider = Some(Value),

					"State" => Row.State = Some(Value),

					_ => {
						return Err(format!(
							"Override_Invalid:Unknown_Field:{}",
							Key
						));
					},
				}
			}

			Rows.push(Row);
		}
	}

	if !Found {
		return Err("Override_Invalid:OVERRIDES_missing".into());
	}

	Ok(Rows)
}

/// Reads `<WaterDir>/Shortcuts.json` when present into sorted shortcut rows.
/// Missing file yields an empty map; malformed JSON refuses before any write.
fn Shortcuts_Of(
	WaterDir:&std::path::Path,
) -> Result<BBTreeMap<String, ShortcutRow>, String> {
	let Path = WaterDir.join("Shortcuts.json");

	let Some(Text) = Hosted::File::ReadOptional::Fn(&Path) else {
		return Ok(BBTreeMap::new());
	};

	let Value = Tabular::JSON::Parse(&Text)?;

	let List = Value
		.get("shortcuts")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let mut Out:BBTreeMap<String, ShortcutRow> = BBTreeMap::new();

	for Item in List {
		let Surface =
			Item.get("Surface").and_then(|Item| Item.as_str()).unwrap_or("");

		let Provider = Item
			.get("Provider")
			.and_then(|Item| Item.as_str())
			.unwrap_or("Native");

		if Surface.is_empty() || Provider != "Native" {
			continue;
		}

		let Kind =
			Item.get("Kind").and_then(|Item| Item.as_str()).unwrap_or("pure");

		let Row = Out.entry(Surface.to_string()).or_insert_with(|| {
			ShortcutRow { Kind:Kind.to_string(), Entries:BBTreeSet::new() }
		});

		if Row.Kind.is_empty() {
			Row.Kind = Kind.to_string();
		}

		let Entries = Item
			.get("Entries")
			.and_then(|Item| Item.as_array())
			.cloned()
			.unwrap_or_default();

		for Entry in Entries {
			let Args =
				Entry.get("Args").and_then(|Item| Item.as_str()).unwrap_or("");

			let Result = Entry
				.get("Result")
				.and_then(|Item| Item.as_str())
				.unwrap_or("");

			if Args.is_empty() {
				continue;
			}

			Row.Entries.insert((Args.to_string(), Result.to_string()));
		}
	}

	Ok(Out)
}

/// Writes the generated tree and returns the number of files emitted.
pub fn Fn(
	Mountain:&std::path::Path,

	WaterDir:&std::path::Path,
) -> Result<usize, String> {
	let Value =
		Hosted::Map::Read::Fn(&WaterDir.join("Map").join("Mountain.json"))
			.map_err(|Error| {
				match Error {
					Hosted::Map::Error::Enum::Read(_) => {
						"Map_Missing".to_string()
					},

					Hosted::Map::Error::Enum::Parse(Message) => Message,
				}
			})?;

	let Rows:Vec<serde_json::Value> = Hosted::Map::Rows::Fn(&Value)
		.map(|Rows| Rows.to_vec())
		.unwrap_or_default();

	let Surfaces = Hosted::Dictionary::ReadUnchecked::Fn(
		&WaterDir.join("Dictionary.json"),
	)
	.map_err(|_| "Dictionary_Missing".to_string())?;

	if Surfaces.is_empty() {
		return Err("Dictionary_Missing".into());
	}

	// Validate every emitted surface/tile/candidate before any write, and
	// collect the unique surfaces in sorted order for deterministic output.
	let mut Selected:BBTreeMap<String, RowData> = BBTreeMap::new();

	for Row in Rows.iter() {
		let Match = Hosted::Map::Match::Fn(Row);

		let Candidate = Hosted::Map::Field::Fn(Row, "candidate").unwrap_or("");

		if Match == "none" || Candidate.is_empty() {
			continue;
		}

		if !Surfaces.contains(Candidate) {
			return Err(format!(
				"Emit refused: Non_Schema_Surface:{}",
				Candidate
			));
		}

		if let Some(Declared) = Hosted::Map::Field::Fn(Row, "surface") {
			if !Declared.is_empty() && !Surfaces.contains(Declared) {
				return Err(format!(
					"Emit refused: Non_Schema_Surface:{}",
					Declared
				));
			}
		}

		let Tile = Hosted::Map::Field::Fn(Row, "tile")
			.filter(|Item| !Item.is_empty())
			.map(|Item| Item.to_string())
			.unwrap_or_else(|| format!("Mountain/{}", Candidate));

		let Provider = Hosted::Map::Field::Fn(Row, "provider")
			.filter(|Item| !Item.is_empty())
			.unwrap_or("Passthrough")
			.to_string();

		let State = Hosted::Map::Field::Fn(Row, "state")
			.filter(|Item| !Item.is_empty())
			.unwrap_or("ProductTile")
			.to_string();

		Selected.entry(Candidate.to_string()).or_insert(RowData {
			Surface:Candidate.to_string(),
			Tile,
			Match:Match.to_string(),
			Provider,
			State,
		});
	}

	let Shortcuts = Shortcuts_Of(WaterDir)?;

	// Protocol shape methods feed Mountain's method/dispatch tables; an absent
	// Protocol.json yields no methods and malformed JSON refuses before writes.
	let Shape_Methods = crate::RPC::Protocol_Methods(WaterDir)?;

	// Parity-proven shortcuts promote matching generated rows to Native.
	for (Surface, _Shortcut) in Shortcuts.iter() {
		if let Some(Row) = Selected.get_mut(Surface) {
			Row.Provider = "Native".to_string();
		}
	}

	let OverrideRoot = Override_Root(WaterDir);

	// Authored override rows are emitted as the separate override mirror, not
	// merged into generated rows: the generated table stays `ProductTile` and
	// runtime lookup prefers the override table under `Water_Override`.
	// Validate every row against the same dictionary before anything is
	// written.
	let OverrideRowsPath = OverrideRoot.join("Overrides.rs");

	let mut Overrides_Data:BBTreeMap<String, RowData> = BBTreeMap::new();

	if OverrideRowsPath.is_file() {
		let OverrideText = Hosted::File::Read::Fn(&OverrideRowsPath)?;

		for Override in Parse_Overrides(&OverrideText)? {
			let Surface = Override
				.Surface
				.clone()
				.filter(|Item| !Item.is_empty())
				.ok_or_else(|| {
					"Override_Invalid:Missing_Surface".to_string()
				})?;

			if !Surfaces.contains(&Surface) {
				return Err(format!(
					"Emit refused: Non_Schema_Surface:{}",
					Surface
				));
			}

			if Overrides_Data.contains_key(&Surface) {
				return Err(format!(
					"Override_Invalid:Duplicate_Surface:{}",
					Surface
				));
			}

			if let Some(Provider) = Override.Provider.as_deref() {
				if !matches!(
					Provider,
					"Native" | "Relay" | "Discard" | "Passthrough"
				) {
					return Err(format!(
						"Override_Invalid:Provider:{}",
						Provider
					));
				}
			}

			if let Some(State) = Override.State.as_deref() {
				if State != "Override" {
					return Err(format!("Override_Invalid:State:{}", State));
				}
			}

			let Base = Selected.get(&Surface);

			let Tile = Override
				.Tile
				.or_else(|| Base.map(|Row| Row.Tile.clone()))
				.unwrap_or_else(|| format!("Mountain/{}", Surface));

			let Match = Override
				.Match
				.or_else(|| Base.map(|Row| Row.Match.clone()))
				.unwrap_or_else(|| "override".to_string());

			let Provider = Override
				.Provider
				.or_else(|| Base.map(|Row| Row.Provider.clone()))
				.unwrap_or_else(|| {
					if Shortcuts.contains_key(&Surface) {
						"Native".to_string()
					} else {
						"Passthrough".to_string()
					}
				});

			let State = Override.State.unwrap_or_else(|| "Override".into());

			Overrides_Data.insert(
				Surface.clone(),
				RowData { Surface, Tile, Match, Provider, State },
			);
		}
	}

	// Product-only emission: keep only rows promoted to `ProductTile` in the
	// R2P2 ledger; policy-skipped, unobservable, control and candidate rows
	// never reach the product tree.
	let Product_Tiles = crate::Gate::Product_Tiles(WaterDir)?;

	let Non_Product:Vec<String> = Selected
		.keys()
		.filter(|Surface| !Product_Tiles.contains(*Surface))
		.cloned()
		.collect();

	for Surface in Non_Product {
		Selected.remove(&Surface);
	}

	// Resolve the ExtHostRPC/* rows once; Mountain's Generated/Water/RPC.rs and
	// the sibling Vine tree consume the same sorted rows and digest.
	let RPCRows:Vec<crate::RPC::Row> = Selected
		.iter()
		.filter_map(|(Surface, Row)| {
			let Shape = Surface.strip_prefix("ExtHostRPC/")?;

			Some(crate::RPC::Row {
				Surface:Surface.clone(),
				Shape:Shape.to_string(),
				Side:crate::RPC::Side_Of(Shape).to_string(),
				Tile:Row.Tile.clone(),
				Match:Row.Match.clone(),
				Provider:Row.Provider.clone(),
				State:Row.State.clone(),
			})
		})
		.collect();

	// Product-boundary gate: every row destined for Mountain, Vine or
	// Cocoon must be a corroborated ProductTile in RouteState.json before any
	// write.
	let mut Gate_Surfaces:BBTreeSet<String> =
		Selected.keys().cloned().collect();

	// Authored override rows are emitted into Mountain's override tree, so
	// they pass the same product boundary as generated rows.
	Gate_Surfaces.extend(Overrides_Data.keys().cloned());

	let Cocoon_Dir = Mountain
		.parent()
		.map(|Parent| Parent.join("Cocoon"))
		.filter(|Dir| Dir.is_dir());

	if Cocoon_Dir.is_some() {
		Gate_Surfaces.extend(crate::Cocoon::Surfaces(WaterDir)?);
	}

	let Gate_List:Vec<String> = Gate_Surfaces.into_iter().collect();

	let _Report = crate::Gate::Require(WaterDir, &Gate_List)?;

	let Route_Selection = crate::Route::Read(WaterDir)?;

	let Out = match crate::Tree::Generated(Mountain, "Mountain") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Mountain".to_string()
			);
		},
	};

	Hosted::File::Ensure::Fn(&Out)?;

	let mut Modules:Vec<TokenStream> = vec![
		quote! {
			#[path = "Contract.rs"]
			pub mod Contract;
		},
		quote! {
			#[path = "Surfaces.rs"]
			pub mod Surfaces;
		},
	];

	let mut Matrix:Vec<TokenStream> = Vec::new();

	let mut SurfaceRows:Vec<TokenStream> = Vec::new();

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	let mut Count = 0usize;

	for (Surface, Row) in Selected.iter() {
		let Tile = &Row.Tile;

		let Match = &Row.Match;

		let Provider = &Row.Provider;

		let State = &Row.State;

		let Relative = format!("{}.rs", Surface);

		let Path = Out.join(&Relative);

		let ModuleName = Surface.replace('/', "_");

		let Module = Hosted::Code::Ident::Fn(&ModuleName);

		let Body = Hosted::Code::Pretty::Fn(
			quote! {
				use super::Contract::Surface;

				/// Tile id.
				pub const TILE:&str = #Tile;

				/// Matched VS Code surface.
				pub const SURFACE:&str = #Surface;

				/// Match kind.
				pub const MATCH:&str = #Match;

				/// Generated default implementation of the surface contract.
				pub struct Default;

				impl Surface for Default {
					const TILE:&'static str = self::TILE;

					const SURFACE:&'static str = self::SURFACE;

					fn Handle(&self, Args:&str) -> Result<String, String> {
						Err(format!("Passthrough:{}", self::SURFACE))
					}
				}
			},
			&format!("//! # {}", Surface),
		);

		crate::Write::Fn(&Path, &Body)?;

		Emitted.insert(Relative.clone());

		Modules.push(quote! {
			/// Emitted tile module for `#Surface`.
			#[path = #Relative]
			pub mod #Module;
		});

		Matrix.push(quote! { (#Tile, #Surface, #Match) });

		SurfaceRows.push(quote! {
			Row {
				Surface: #Surface,
				Tile: #Tile,
				Match: #Match,
				Provider: #Provider,
				State: #State,
			}
		});

		Count += 1;
	}

	if !RPCRows.is_empty() {
		let RPCFile =
			crate::RPC::Mountain_Source_With(&RPCRows, &Shape_Methods)?;

		crate::Write::Fn(&Out.join("RPC.rs"), &RPCFile)?;

		Emitted.insert("RPC.rs".into());

		Modules.push(quote! {
			/// Generated RPC handler rows for `ExtHostRPC/*` surfaces.
			#[path = "RPC.rs"]
			pub mod RPC;
		});

		Count += 1;
	}

	let mut NativeRows:Vec<TokenStream> = Vec::new();

	for (Surface, Shortcut) in Shortcuts.iter() {
		let Some(Row) = Selected.get(Surface) else {
			continue;
		};

		if Row.Provider != "Native" {
			continue;
		}

		let Kind = &Shortcut.Kind;

		for (Args, Result) in Shortcut.Entries.iter() {
			NativeRows.push(quote! {
				Handler {
					Surface: #Surface,
					Kind: #Kind,
					Args: #Args,
					Result: #Result,
				}
			});
		}
	}

	let SurfacesFile = Hosted::Code::Pretty::Fn(
		quote! {
			/// One generated surface row: dispatch metadata for a surface.
			#[allow(non_snake_case)]
			#[derive(Clone, Copy, Debug)]
			pub struct Row {
				/// Matched VS Code surface.
				pub Surface:&'static str,

				/// Tile id.
				pub Tile:&'static str,

				/// Match kind.
				pub Match:&'static str,

				/// Dispatch provider (`Native`, `Relay`, `Discard`, or
				/// `Passthrough`).
				pub Provider:&'static str,

				/// Row state (`ProductTile` or `Override`).
				pub State:&'static str,
			}

			/// The single generated surface table, sorted by `Surface`.
			pub const SURFACES:&[Row] = &[
				#(#SurfaceRows),*
			];

			/// One generated Native handler entry: deterministic
			/// `(Surface, Args) -> Result` recorded from a parity shortcut.
			#[allow(non_snake_case)]
			#[derive(Clone, Copy, Debug)]
			pub struct Handler {
				/// Native surface name.
				pub Surface:&'static str,

				/// Handler kind (`handler`, `grammar`, `default` or `pure`).
				pub Kind:&'static str,

				/// Recorded call arguments sample.
				pub Args:&'static str,

				/// Recorded call result sample.
				pub Result:&'static str,
			}

			/// The generated Native handler table, sorted by `Surface` then
			/// `Args`.
			pub const NATIVE:&[Handler] = &[
				#(#NativeRows),*
			];
		},
		"",
	);

	crate::Write::Fn(&Out.join("Surfaces.rs"), &SurfacesFile)?;

	Emitted.insert("Surfaces.rs".into());

	Count += 1;

	let ContractFile = Hosted::Code::Pretty::Fn(
		quote! {
			/// Generic surface contract implemented by every generated tile
			/// and authored override.
			#[allow(non_snake_case)]
			pub trait Surface {
				/// Tile id.
				const TILE:&'static str;

				/// Matched VS Code surface.
				const SURFACE:&'static str;

				/// Handle a call against this surface.
				fn Handle(&self, Args:&str) -> Result<String, String>;
			}

			/// Registry backed by the generated row table.
			pub struct Registry;

			#[allow(non_snake_case)]
			impl Registry {
				/// Row table derived from `Surfaces::SURFACES`.
				pub const TABLE:&'static [super::Surfaces::Row] =
					super::Surfaces::SURFACES;

				/// Find the row for `Surface`.
				pub fn Find(
					Surface:&str,
				) -> Option<&'static super::Surfaces::Row> {
					Self::TABLE.iter().find(|Row| Row.Surface == Surface)
				}

				/// Replay a `Native` call through the generated handler
				/// table keyed by `(Surface, Args)`.
				pub fn Native(
					Surface:&str,

					Args:&str,
				) -> Result<String, String> {
					let mut Matches = super::Surfaces::NATIVE
						.iter()
						.filter(|Item| {
							Item.Surface == Surface && Item.Args == Args
						});

					let Some(First) = Matches.next() else {
						return Err("Native_Miss".to_string());
					};

					if Matches.next().is_some() {
						return Err("Native_Ambiguous".to_string());
					}

					Ok(First.Result.to_string())
				}

				/// Dispatch to the provider recorded for `Surface` in
				/// `Surfaces.rs`.
				pub fn Handle(
					Surface:&str,

					Args:&str,
				) -> Result<String, String> {
					let Some(Row) = Self::Find(Surface) else {
						return Err(format!("Unknown_Surface:{}", Surface));
					};

					match (Row.Provider, Row.State) {
						("Native", _) => Self::Native(Surface, Args),
						("Relay", _) => Err(format!("Relay:{}", Surface)),
						("Discard", _) => Ok(String::new()),
						(_, _) => Err(format!("Passthrough:{}", Surface)),
					}
				}
			}
		},
		"",
	);

	crate::Write::Fn(&Out.join("Contract.rs"), &ContractFile)?;

	Emitted.insert("Contract.rs".into());

	Count += 1;

	if !Route_Selection.Rows.is_empty() {
		let RouteFile = crate::Route::Mountain_Source(&Route_Selection);

		crate::Write::Fn(&Out.join("Route.rs"), &RouteFile)?;

		Emitted.insert("Route.rs".into());

		let Summary_Dir = crate::Route::Ledger_Path(WaterDir)
			.and_then(|Path| Path.parent().map(|Parent| Parent.to_path_buf()))
			.unwrap_or_else(|| WaterDir.to_path_buf());

		let Reverse_Artifacts = crate::Summary::Reverse_Artifacts(WaterDir);

		crate::Summary::Write(
			&Summary_Dir,
			&Route_Selection,
			&Reverse_Artifacts,
		)?;

		Modules.push(quote! {
			/// Generated route/variant records and invariants.
			#[path = "Route.rs"]
			pub mod Route;
		});

		Count += 1;
	}

	let ModuleFile = Hosted::Code::Pretty::Fn(
		quote! { #(#Modules)* },
		&Hosted::Markdown::FenceBody::Fn(include_str!("Module.md")),
	);

	crate::Write::Fn(&Out.join("Module.rs"), &ModuleFile)?;

	Emitted.insert("Module.rs".into());

	Count += 1;

	let MatrixFile = Hosted::Code::Pretty::Fn(
		quote! {
			pub const TILE:&[(&str, &str, &str)] = &[
				#(#Matrix),*
			];
		},
		"",
	);

	crate::Write::Fn(&Out.join("Matrix.rs"), &MatrixFile)?;

	Emitted.insert("Matrix.rs".into());

	Count += 1;

	if let Some(Vine) = Mountain
		.parent()
		.map(|Parent| Parent.join("Vine"))
		.filter(|Vine| Vine.is_dir())
	{
		Count += crate::Vine::Write_Vine(&Vine, &RPCRows, WaterDir)?;
	}

	for Element in crate::SurfaceTree::Elements().iter().copied() {
		if let Some(Dir) = Mountain
			.parent()
			.map(|Parent| Parent.join(Element))
			.filter(|Dir| Dir.is_dir())
		{
			Count +=
				crate::SurfaceTree::Write_Element(&Dir, WaterDir, Element)?;
		}
	}

	if let Some(Cocoon) = Cocoon_Dir.as_deref() {
		Count += crate::Cocoon::Write_Cocoon(Cocoon, WaterDir)?;
	}

	let GeneratedRoot = WaterDir.join("Generated").join("Water");

	if GeneratedRoot.is_dir() {
		let Items = Hosted::Walk::Files::Fn(&GeneratedRoot, None);

		for Item in Items {
			if let Ok(Relative) = Item.strip_prefix(&GeneratedRoot) {
				let Dest = Out.join(Relative);

				Hosted::File::Copy::Fn(&Item, &Dest)?;

				let RelativeText =
					Spatial::Path::Relative_Or(&GeneratedRoot, &Item);

				Emitted.insert(RelativeText);

				Count += 1;
			}
		}
	}

	let OverrideOut = match crate::Tree::Override(Mountain, "Mountain") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Mountain".to_string()
			);
		},
	};

	if OverrideRoot.is_dir() {
		let Readme = OverrideRoot.join("README.md");

		if !Readme.is_file() {
			let Example = "VSCodeAPI/languages/registerHoverProvider";

			let _ = crate::Write::Fn(
				&Readme,
				&crate::Readme::Fn(
					Example,
					&format!("Mountain/{}", Example),
					"exact",
				),
			);
		}

		let Overrides = Hosted::Walk::Files::Fn(&OverrideRoot, None);

		let mut OverrideModules:Vec<TokenStream> = Vec::new();

		let mut OverrideRows:Vec<TokenStream> = Vec::new();

		let mut Indexed:BBTreeSet<String> = BBTreeSet::new();

		// The authored `Overrides.rs` rows are the override mirror, emitted
		// beside the copied override modules and indexed first in
		// `Override/Module.rs`. They never rewrite generated rows. The mirror
		// is always written for an override tree so `Override::Surfaces` is
		// always declared, even when `Overrides.rs` is absent or empty.
		{
			Hosted::File::Ensure::Fn(&OverrideOut)?;

			let OverrideSurfaceRows:Vec<TokenStream> = Overrides_Data
				.iter()
				.map(|(Surface, Row)| {
					let Tile = &Row.Tile;

					let Match = &Row.Match;

					let Provider = &Row.Provider;

					let State = &Row.State;

					quote! {
						Row {
							Surface: #Surface,
							Tile: #Tile,
							Match: #Match,
							Provider: #Provider,
							State: #State,
						}
					}
				})
				.collect();

			let SurfacesFile = Hosted::Code::Pretty::Fn(
				quote! {
					/// One emitted surface row.
					pub struct Row {
						/// Surface name.
						pub Surface:&'static str,

						/// Tile id.
						pub Tile:&'static str,

						/// Match kind.
						pub Match:&'static str,

						/// Provider kind.
						pub Provider:&'static str,

						/// Emission state.
						pub State:&'static str,
					}

					/// Emitted surface rows, sorted by surface.
					pub const SURFACES:&[Row] = &[
						#(#OverrideSurfaceRows),*
					];
				},
				"//! # Surfaces\n//! Authored override surface table (surface, \
				 tile, match, provider, state)\n//! mirrored from \
				 `Water/Override/Water/Overrides.rs`; rows sorted by surface.",
			);

			crate::Write::Fn(&OverrideOut.join("Surfaces.rs"), &SurfacesFile)?;

			OverrideModules.push(quote! {
				/// Authored override surface row table.
				#[path = "Surfaces.rs"]
				pub mod Surfaces;
			});

			Count += 1;
		}

		for Item in Overrides.iter() {
			let Ok(Relative) = Item.strip_prefix(&OverrideRoot) else {
				continue;
			};

			let RelativeText = Spatial::Path::Relative_Or(&OverrideRoot, Item);

			if !RelativeText.ends_with(".rs")
				|| RelativeText == "Module.rs"
				|| RelativeText == "Matrix.rs"
				|| RelativeText == "Overrides.rs"
				|| RelativeText == "Surfaces.rs"
				|| RelativeText.ends_with(".json")
			{
				continue;
			}

			let Dest = OverrideOut.join(Relative);

			Hosted::File::Copy::Fn(Item, &Dest)?;

			Indexed.insert(RelativeText.clone());

			let Flat = Spatial::Path::Strip_Suffix(&RelativeText, ".rs")
				.replace('/', "_");

			let Module = Hosted::Code::Ident::Fn(&Flat);

			OverrideModules.push(quote! {
				#[path = #RelativeText]
				pub mod #Module;
			});

			let Text = Hosted::File::Read::Fn(Item).unwrap_or_default();

			let Tile =
				Hosted::Code::Const::Fn(&Text, "TILE").unwrap_or_else(|| {
					format!(
						"Mountain/{}",
						Spatial::Path::Strip_Suffix(&RelativeText, ".rs")
					)
				});

			let Surface =
				Hosted::Code::Const::Fn(&Text, "SURFACE").unwrap_or_default();

			let Match = Hosted::Code::Const::Fn(&Text, "MATCH")
				.unwrap_or_else(|| "override".into());

			OverrideRows.push(quote! { (#Tile, #Surface, #Match) });

			Count += 1;
		}

		// Pre-existing authored override modules in the destination tree are
		// never deleted or overwritten by Emit; index them alongside the
		// source-copied modules so a hand-authored override tile stays
		// compiled and present in `Override::Matrix`.
		for Item in Hosted::Walk::Files::Fn(&OverrideOut, Some("rs")) {
			let Ok(Relative) = Item.strip_prefix(&OverrideOut) else {
				continue;
			};

			let RelativeText = Spatial::Path::Relative_Or(&OverrideOut, &Item);

			if RelativeText == "Module.rs"
				|| RelativeText == "Matrix.rs"
				|| RelativeText == "Overrides.rs"
				|| RelativeText == "Surfaces.rs"
				|| Indexed.contains(&RelativeText)
			{
				continue;
			}

			let Flat = Spatial::Path::Strip_Suffix(&RelativeText, ".rs")
				.replace('/', "_");

			let Module = Hosted::Code::Ident::Fn(&Flat);

			OverrideModules.push(quote! {
				#[path = #RelativeText]
				pub mod #Module;
			});

			let Text = Hosted::File::Read::Fn(&Item).unwrap_or_default();

			let Tile =
				Hosted::Code::Const::Fn(&Text, "TILE").unwrap_or_else(|| {
					format!(
						"Mountain/{}",
						Spatial::Path::Strip_Suffix(&RelativeText, ".rs")
					)
				});

			let Surface =
				Hosted::Code::Const::Fn(&Text, "SURFACE").unwrap_or_default();

			let Match = Hosted::Code::Const::Fn(&Text, "MATCH")
				.unwrap_or_else(|| "override".into());

			OverrideRows.push(quote! { (#Tile, #Surface, #Match) });

			Indexed.insert(RelativeText);
		}

		{
			Hosted::File::Ensure::Fn(&OverrideOut)?;

			crate::Write::Fn(
				&OverrideOut.join("Module.rs"),
				&Hosted::Code::Pretty::Fn(
					quote! { #(#OverrideModules)* },
					"// # Override::Module: the authored override module index\n//\n\
					 // ## Contract\n//\n// - Declares `Surfaces` (the emitted \
					 override row table) and one module per authored override \
					 file under this tree.\n// - `MUST NOT` be edited by hand: \
					 Water writes this index; the next `Water Emit` overwrites \
					 it (mechanism: generated output).\n//\n// ## Limits\n//\n\
					 // - Nothing at this level: declaration file; the child \
					 modules own the override surface table and each override \
					 tile.",
				),
			)?;

			crate::Write::Fn(
				&OverrideOut.join("Matrix.rs"),
				&Hosted::Code::Pretty::Fn(
					quote! {
						pub const TILE:&[(&str, &str, &str)] = &[
							#(#OverrideRows),*
						];
					},
					"// # Override::Matrix: the authored override tile table\n//\n\
					 // ## Contract\n//\n// - `TILE`: rows of `(tile, surface, \
					 match)` for each authored override `.rs` module; every row \
					 names a surface present in `Override::Surfaces::SURFACES`.\n\
					 // - `MUST NOT` be edited by hand: Water writes this file; \
					 the next `Water Emit` overwrites it (mechanism: generated \
					 output).\n//\n// ## Limits\n//\n// - Lists only authored \
					 override `.rs` modules, not every `Overrides.rs` row; the \
					 full override row table is `Override::Surfaces::SURFACES`.",
				),
			)?;
		}
	}

	// Remove stale files recorded in the previous manifest that are not in the
	// new set; never touch files that were not in the manifest.
	Write_Manifest(&Out, &Emitted)?;

	Ok(Count)
}
