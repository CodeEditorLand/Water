//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of Water verbs, one variant per command spelling
//!   (`Demo`, `VSCode`, `Shock`, `Switch`, `Drain`, `Map`, `Dictionary`,
//!   `SurfaceTable`, `Emit`, `Environment`, `Typecheck`, `Surface`, `Schema`,
//!   `Coverage`, `Route`, `Corroborate`, `RouteState`, `Reverse`, `Parity`,
//!   `Flow`, `Selfcheck`, `Docs`, `Node`, `Harness`, `NodeBuild`, `Policy`,
//!   `Oracle`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `CLI::Run` modules own the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

use std::path::PathBuf;

use clap::Subcommand;

/// The Water verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Run the miniature demo
	#[command(name = "Demo")]
	Demo {
		/// The demo directory; defaults to `Target/WaterDemo` under the
		/// crate
		#[arg(long = "Dir")]
		Dir:Option<PathBuf>,
	},

	/// Parse the VS Code tree into fabric/dictionary/promoter/parameters
	#[command(name = "VSCode")]
	VSCode {
		/// The VS Code editor repository
		#[arg(long = "Repo")]
		Repo:PathBuf,

		/// The output directory the parsed files are written to
		#[arg(long = "Dir")]
		Dir:PathBuf,
	},

	/// Attach the probe addon silently at the given targets
	#[command(name = "Shock")]
	Shock {
		/// One or more comma-separated inspector targets
		#[arg(long = "Target")]
		Target:String,

		/// The directory the probe events are drained into
		#[arg(long = "Dir")]
		Dir:PathBuf,
	},

	/// Switch the probe on or off
	#[command(name = "Switch")]
	Switch {
		/// One or more comma-separated inspector targets
		#[arg(long = "Target")]
		Target:String,

		/// `on` or `off`
		#[arg(long = "Mode")]
		Mode:String,
	},

	/// Drain in-memory events and run Splash
	#[command(name = "Drain")]
	Drain {
		/// One or more comma-separated inspector targets
		#[arg(long = "Target")]
		Target:String,

		/// The water directory the repository is read from
		#[arg(long = "Dir")]
		Dir:PathBuf,
	},

	/// Build the schema surface name map
	#[command(name = "Map")]
	Map {
		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Augment Dictionary.json candidates with observed coverage surfaces
	#[command(name = "Dictionary")]
	Dictionary {
		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Generate SurfaceTable.json, SurfaceTable.rs and SurfaceTable.ts
	#[command(name = "SurfaceTable")]
	SurfaceTable {
		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Emit the generated tree (+ Override overlay)
	#[command(name = "Emit")]
	Emit {
		/// The Mountain root the generated files are written into
		#[arg(long = "Mountain")]
		Mountain:PathBuf,

		/// The water directory holding the override overlay
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,

		/// Emit into a temporary tree and compare with the committed
		/// `Configuration/Generated/Water` tree instead of writing (R22 gate)
		#[arg(long = "Check")]
		Check:bool,
	},

	/// Provision an ephemeral pnpm environment
	#[command(name = "Environment")]
	Environment {
		/// The VS Code editor repository
		#[arg(long = "Editor")]
		Editor:PathBuf,

		/// The environment directory to provision
		#[arg(long = "Out")]
		Out:PathBuf,

		/// `development`, `production` or `extension`
		#[arg(long = "Role")]
		Role:String,
	},

	/// Type-check with tsrs (library)
	#[command(name = "Typecheck")]
	Typecheck {
		/// The directory holding the tsconfig to check
		#[arg(long = "Path")]
		Path:PathBuf,
	},

	/// Generate the FeatureSurface map
	#[command(name = "Surface")]
	Surface {
		/// The Common root
		#[arg(long = "Common")]
		Common:PathBuf,

		/// The Mountain root
		#[arg(long = "Mountain")]
		Mountain:PathBuf,

		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Write Schema.json from the Editor's VS Code schema files
	#[command(name = "Schema")]
	Schema {
		/// The VS Code editor repository
		#[arg(long = "Editor")]
		Editor:PathBuf,

		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Compute the coverage ledger (declared/emitted/observed/gap)
	#[command(name = "Coverage")]
	Coverage {
		/// The VS Code editor repository
		#[arg(long = "Editor")]
		Editor:PathBuf,

		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Run the hard route gate over Coverage.json (gap == 0, policyMissing ==
	/// 0, unmatched == 0); with `--Promote`, promote corroborated rows to
	/// ProductTile after the gate passes
	#[command(name = "Route")]
	Route {
		/// The water directory holding Coverage.json
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,

		/// Promote corroborated rows to ProductTile after the route gate
		/// passes
		#[arg(long = "Promote")]
		Promote:bool,
	},

	/// Write Corroboration.json for every route-observed surface with a
	/// Policy witness
	#[command(name = "Corroborate")]
	Corroborate {
		/// The water directory holding Coverage.json
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Write RouteState.json from Coverage.json route + Policy/Unobservable
	/// ledgers
	#[command(name = "RouteState")]
	RouteState {
		/// The water directory holding Coverage.json
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Write Routes.json with named routes, combinations, profiles and
	/// overlays
	#[command(name = "Routes")]
	Routes {
		/// The water directory holding the target ledgers
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Reverse observed events into Mountain-side stubs (Reverse.json)
	#[command(name = "Reverse")]
	Reverse {
		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Classify replay parity and write Parity.json + receipts
	#[command(name = "Parity")]
	Parity {
		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Run the fixpoint flow until digest-stable
	#[command(name = "Flow")]
	Flow {
		/// The VS Code editor repository
		#[arg(long = "Editor")]
		Editor:PathBuf,

		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,

		/// How many passes to allow
		#[arg(long = "MaxPasses", default_value_t = 8)]
		MaxPasses:u32,

		/// Run the live harness inside each pass
		#[arg(long = "Live")]
		Live:bool,
	},

	/// Run the selfcheck gates and write Selfcheck.json
	#[command(name = "Selfcheck")]
	Selfcheck {
		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},

	/// Write GOALS.md metrics from flow, coverage and parity receipts
	#[command(name = "Docs")]
	Docs {
		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,

		/// The documentation directory `GOALS.md` is written into
		#[arg(long = "DocsDir")]
		DocsDir:PathBuf,
	},

	/// Apply the Node patch with git2 (and optionally reset the checkout)
	#[command(name = "Node")]
	Node {
		/// The Node repository
		#[arg(long = "Repo")]
		Repo:PathBuf,

		/// The patch file to apply
		#[arg(long = "Patch")]
		Patch:PathBuf,

		/// Reset the checkout after the patch
		#[arg(long = "Reset")]
		Reset:bool,
	},

	/// Run the live VS Code server harness and write the drained events JSON
	#[command(name = "Harness")]
	Harness {
		/// The upstream VS Code editor checkout (environment roots); the
		/// probed server is Rest's build at
		/// Element/Rest/Target/Microsoft/VSCode
		#[arg(long = "Editor")]
		Editor:PathBuf,

		/// The water directory
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,

		/// The inspector port
		#[arg(long = "Port")]
		Port:u16,
	},

	/// Apply the Node patch, build Node into Prefix, reset Repo, print node
	#[command(name = "NodeBuild")]
	NodeBuild {
		/// The Node repository
		#[arg(long = "Repo")]
		Repo:PathBuf,

		/// The patch file to apply
		#[arg(long = "Patch")]
		Patch:PathBuf,

		/// The prefix Node is installed into
		#[arg(long = "Prefix")]
		Prefix:PathBuf,
	},

	/// Classify VS Code API surfaces into Policy.json
	#[command(name = "Policy")]
	Policy {
		/// The VS Code editor repository
		#[arg(long = "Editor")]
		Editor:PathBuf,

		/// The water directory `Policy.json` is written into
		#[arg(long = "Out")]
		Out:PathBuf,
	},

	/// Run the bounded VS Code test-suite oracle and write Oracle.json +
	/// receipt
	#[command(name = "Oracle")]
	Oracle {
		/// The VS Code editor repository
		#[arg(long = "Editor")]
		Editor:PathBuf,

		/// The water directory Oracle.json is written into
		#[arg(long = "WaterDir")]
		WaterDir:PathBuf,
	},
}
