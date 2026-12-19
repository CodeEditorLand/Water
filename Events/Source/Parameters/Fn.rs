//! # Parameters::Fn: parameters from the environment
//!
//! ## What this is
//!
//! Reads `WATER_MAX_DEPTH`, `WATER_MAX_EVENTS`, `WATER_FLOW`, `WATER_SURFACES`
//! (comma-separated), `WATER_HOOKS` (comma-separated), `WATER_WEAVE`.
//!
//! ## What it refuses
//!
//! - Unparsable numbers: defaults.

fn List(Name:&str) -> Vec<String> {
	std::env::var(Name)
		.map(|Item| {
			Item.split(',')
				.map(|Each| Each.trim().to_string())
				.filter(|Each| !Each.is_empty())
				.collect()
		})
		.unwrap_or_default()
}

/// Builds the parameters from the environment and the addon path.
pub fn Fn(ProbePath:&str) -> crate::Parameters::Struct {
	let Hooks = List("WATER_HOOKS");

	crate::Parameters::Struct {
		MaxDepth:std::env::var("WATER_MAX_DEPTH")
			.ok()
			.and_then(|Item| Item.parse::<i32>().ok())
			.unwrap_or(8),

		MaxEvents:crate::MaxEvents::Fn() as i32,

		Flow:std::env::var("WATER_FLOW").unwrap_or_else(|_| "flow".to_string()),

		ProbePath:ProbePath.to_string(),

		Pid:std::process::id() as i32,

		Surfaces:List("WATER_SURFACES"),

		Hooks:if Hooks.is_empty() {
			vec![
				"vscode".into(),
				"builtins".into(),
				"rpc".into(),
				"child_process".into(),
			]
		} else {
			Hooks
		},

		Weave:std::env::var("WATER_WEAVE").unwrap_or_else(|_| "R3".to_string()),
	}
}
