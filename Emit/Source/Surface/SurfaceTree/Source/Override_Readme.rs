//! # Emit::SurfaceTree::Source::Override_Readme: Renders the override scaffold README for `Name`
//!
//! ## Contract
//!
//! - Leaf `Source::Override_Readme` of `Emit::SurfaceTree`; the parent router
//!   contract applies.

/// Renders the override scaffold README for `Name`.
pub(crate) fn Fn(Name:&str) -> String {
	let mut Out = Hosted::Text::Builder::Struct::New();

	Out.Line(&format!("# {} Override", Name));

	Out.Line("");

	Out.Line(&format!(
		"Authored overrides for {}'s generated surface tree live here. They consume",
		Name
	));

	Out.Line(
		"the generated `SurfaceID`/`SurfaceRow` registry from `../Generated/SurfaceTable.js`",
	);

	Out.Line(
		"and wrap legacy hand tables until parity proves the generated table replaces them.",
	);

	Out.Line("");

	Out.Line(
		"Do not edit `Configuration/Generated/` by hand; regenerate with `Water Emit`.",
	);

	Out.Finish()
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;
