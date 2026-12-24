//! # Emit::SurfaceTree::Source::Module_Source: Renders `Configuration/Generated/Module.ts`, the generated module index, through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::Module_Source` of `Emit::SurfaceTree`; the parent router contract applies.

/// Renders `Configuration/Generated/Module.ts`, the generated module index,
/// through the TypeScript machine.
pub(crate) fn Fn(
	Emitted:&BBTreeSet<String>,

	At:&Path,
) -> Result<String, String> {
	let Sections:Vec<Section> = Emitted
		.iter()
		.filter(|File| *File != "Module.ts" && File.ends_with(".ts"))
		.map(|File| {
			let Stem = File.strip_suffix(".ts").unwrap_or(File.as_str());

			Section::Text(format!("export * from \"./{Stem}.js\";\n"))
		})
		.collect();

	use Syntactic::TypeScript::Model::{Module::Struct as Module, Module::Section::Enum as Section};

	Machine::Entry::Module_At::Fn(&Module { Sections }, At)
		.map_err(|Error| format!("Module.ts:{}", Error))
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;
