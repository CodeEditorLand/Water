//! # Events::Parameters: derivable probe parameters
//!
//! ## Contract
//!
//! - `Struct` carries the parameters the addon hands to the probe: `MaxDepth`,
//!   `MaxEvents`, `Flow`, `ProbePath`, `PID`, the declared `Surface`
//!   dictionary, the active `Hook` families and the `Weave`.
//! - `Parameters::Fn::Fn(ProbePath) -> Struct` reads them from the environment;
//!   `Parameters::Derive::Fn(Port, ProbePath) -> Struct` derives them from a
//!   declared surface list.
//! - `MUST` keep both constructors on the same defaults; `Derive` differs only
//!   in `Surface`, which it sets to the supplied ports.
//! - Refuses nothing: unparsable numbers fall back to defaults (mechanism:
//!   `Option`/`unwrap_or`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Fn` and `Derive` own the
//!   constructors.

pub mod Derive;

pub mod Fn;

/// The parameters the addon hands to the probe.
pub struct Struct {

	/// Maximum call depth before a clone is recorded.
	pub MaxDepth:i32,

	/// Maximum rows kept in memory.
	pub MaxEvents:i32,

	/// Default flow id.
	pub Flow:String,

	/// Path of the addon; child processes preload it (`NODE_OPTIONS` /
	/// `--require`).
	pub ProbePath:String,

	/// Process id.
	pub PID:i32,

	/// Declared surfaces (the dictionary the probe covers).
	pub Surface:Vec<String>,

	/// Active hook families (`vscode`, `builtins`, `rpc`, `child_process`).
	pub Hook:Vec<String>,

	/// Weave id (default `R3`).
	pub Weave:String,
}
