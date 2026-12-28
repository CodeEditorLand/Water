//! # Emit::Test::RPC::Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides: Checks RPC row determinism across runs and that override rows stay in the override mirror instead of rewriting the gener
//!
//! ## Contract
//!
//! - Leaf `RPC::Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks RPC row determinism across runs and that override rows stay in the
/// override mirror instead of rewriting the generated RPC table.
#[test]
fn Fn() {

	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let (RootOne, MountainOne, WaterOne) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(Host, "exact"),
		],

		Some(&[Main, Host]),
	);

	let (RootTwo, MountainTwo, WaterTwo) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(Host, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),
		],

		Some(&[Main, Host]),
	);

	assert_eq!(Emit::Emit::Fn(&MountainOne, &WaterOne).expect("emit one"), 7);

	assert_eq!(Emit::Emit::Fn(&MountainTwo, &WaterTwo).expect("emit two"), 7);

	let One = std::fs::read_to_string(
		crate::Support::Override::Generated::Fn(&MountainOne).join("RPC.rs"),
	)
	.expect("one rpc");

	assert_eq!(
		One,

		std::fs::read_to_string(
			crate::Support::Override::Generated::Fn(&MountainTwo)
				.join("RPC.rs")
		)
		.expect("two rpc"),

		"RPC.rs must be deterministic across row order"
	);

	let Before = crate::Support::Text::Digest_Of::Fn(&One);

	crate::Support::Override::Write_Overrides::Fn(
		&WaterOne,

		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{Main}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	Emit::Emit::Fn(&MountainOne, &WaterOne).expect("re-emit");

	let After = std::fs::read_to_string(
		crate::Support::Override::Generated::Fn(&MountainOne).join("RPC.rs"),
	)
	.expect("after rpc");

	assert_eq!(
		Before,

		crate::Support::Text::Digest_Of::Fn(&After),

		"override change must not rewrite the generated RPC digest"
	);

	assert!(
		crate::Support::Text::Squash::Fn(&After).contains(
			&crate::Support::Text::Squash::Fn(&format!(
				"Handler{{Surface:\"{Main}\",Shape:\"MainThreadCommandsShape\",\
			 Side:\"MainThread\",Tile:\"Mountain/{Main}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\",}}"
			))
		),

		"{After}"
	);

	let OverrideText = std::fs::read_to_string(
		MountainOne
			.join("Configuration")
			.join("Override")
			.join("Water")
			.join("Surfaces.rs"),
	)
	.expect("override surfaces");

	assert!(
		crate::Support::Text::Squash::Fn(&OverrideText).contains(
			&crate::Support::Text::Squash::Fn(&format!(
				"Row{{Surface:\"{Main}\",Tile:\"Mountain/{Main}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"Override\""
			))
		),

		"{OverrideText}"
	);

	drop(RootOne);

	drop(RootTwo);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
