//! # Parameters::Fn: parameters from the environment
//!
//! ## Contract
//!
//! - `Fn(ProbePath:&str) -> crate::Parameters::Struct`: reads `WATER_MAX_DEPTH`
//!   (default `8`), `WATER_MAX_EVENTS` via `MaxEvents::Fn`, `WATER_FLOW`
//!   (default `flow`), `WATER_SURFACES` and `WATER_HOOKS` (comma-separated),
//!   and `WATER_WEAVE` (default `R3`); `PID` is `std::process::id()` and
//!   `ProbePath` is the argument.
//! - `MUST` default `Hook` to `vscode`, `builtins`, `rpc`, `child_process` when
//!   `WATER_HOOKS` is unset or yields no item (mechanism: `is_empty`).
//! - Refuses nothing: an unparsable `WATER_MAX_DEPTH` falls back to `8`
//!   (mechanism: `Option::and_then`/`unwrap_or`).
//!
//! ## Limits
//!
//! - Does not validate list items beyond trimming and dropping empty ones.
//! - `MaxEvents` is cast from `usize` to `i32`, so a bound above `i32::MAX`
//!   truncates.

mod List;

/// Builds the parameters from the environment and the addon path.
pub fn Fn(ProbePath:&str) -> crate::Parameters::Struct {

	let Hook = List::Fn("WATER_HOOKS");

	crate::Parameters::Struct {
		Flow:std::env::var("WATER_FLOW").unwrap_or_else(|_| "flow".to_string()),

		Hook:if Hook.is_empty() {
			vec![
				"vscode".into(),

				"builtins".into(),

				"rpc".into(),

				"child_process".into(),
			]
		} else {
			Hook
		},

		MaxDepth:std::env::var("WATER_MAX_DEPTH")
			.ok()
			.and_then(|Item| Item.parse::<i32>().ok())
			.unwrap_or(8),

		MaxEvents:crate::Ring::MaxEvents::Fn() as i32,

		PID:std::process::id() as i32,

		ProbePath:ProbePath.to_string(),

		Surface:List::Fn("WATER_SURFACES"),

		Weave:std::env::var("WATER_WEAVE").unwrap_or_else(|_| "R3".to_string()),
	}
}
