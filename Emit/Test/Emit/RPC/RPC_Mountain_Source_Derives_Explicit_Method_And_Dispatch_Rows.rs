//! # Emit::Test::RPC::RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows: Checks `Mountain_Source` derives explicit method and dispatch rows from `ExtHostRPC/<Shape>/$<method>` input rows withou
//!
//! ## Contract
//!
//! - Leaf `RPC::RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows`
//!   of `Emit::Test`; the parent router contract applies.

/// Checks `Mountain_Source` derives explicit method and dispatch rows from
/// `ExtHostRPC/<Shape>/$<method>` input rows without a protocol map.
#[test]
fn Fn() {
	let Shape = "MainThreadThemingShape";

	let Shape_Surface = format!("ExtHostRPC/{Shape}");

	let Method = "$apply";

	let Method_Surface = format!("ExtHostRPC/{Shape}/{Method}");

	let Rows = vec![
		::Emit::RPC::Row::Struct {
			Surface:Shape_Surface.clone(),

			Shape:Shape.to_string(),

			Side:"MainThread".to_string(),

			Tile:format!("Mountain/{Shape_Surface}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
		::Emit::RPC::Row::Struct {
			Surface:Method_Surface.clone(),

			Shape:format!("{Shape}/{Method}"),

			Side:"MainThread".to_string(),

			Tile:format!("Mountain/{Method_Surface}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
	];

	let Text = ::Emit::RPC::Source::Mountain_Source::Fn(&Rows)
		.expect("mountain source");

	let Flat = crate::Support::Text::Squash::Fn(&Text);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Method{{Surface:\"{Method_Surface}\",Shape:\"{Shape}\",Method:\"{Method}\",Side:\"MainThread\",}}"
		))),

		"{Text}"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Dispatch{{Surface:\"{Method_Surface}\",Shape:\"{Shape}\",Method:\"{Method}\",}}"
		))),

		"{Text}"
	);

	assert_eq!(
		Text,
		::Emit::RPC::Source::Mountain_Source::Fn(&Rows).expect("again"),
		"Mountain source must be deterministic"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
