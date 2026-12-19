//! # Events::Parameters: derivable probe parameters
//!
//! ## What this is
//!
//! The parameters the addon hands to the probe: `MaxDepth`, `MaxEvents`,
//! `Flow`, `ProbePath`, `Pid`, the declared `Surfaces` dictionary, the active
//! `Hooks` and the `Weave`. `Parameters::Fn` reads them from the environment;
//! `Parameters::Derive` derives them from a Fabric's surface list (procedurally
//! generated for maximum coverage/diagnostics).
//!
//! ## What it refuses
//!
//! - Unparsable numbers: fall back to the defaults.

pub mod Derive;

pub mod Fn;

/// Probe parameters.
pub struct Struct {
	/// Maximum call depth before a clone is recorded.
	pub MaxDepth:i32,

	/// Maximum rows kept in memory.
	pub MaxEvents:i32,

	/// Default flow id.
	pub Flow:String,

	/// Absolute path of the addon (children preload it).
	pub ProbePath:String,

	/// Process id.
	pub Pid:i32,

	/// Declared surfaces (the dictionary the probe covers).
	pub Surfaces:Vec<String>,

	/// Active hook families (`vscode`, `builtins`, `rpc`, `child_process`).
	pub Hooks:Vec<String>,

	/// Weave id.
	pub Weave:String,
}
