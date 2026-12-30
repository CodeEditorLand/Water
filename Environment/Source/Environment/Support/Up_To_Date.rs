//! # Environment::Environment::Support::Up_To_Date: reuse check for an existing Out
//!
//! ## Contract
//!
//! - `Fn(Out, OutPackage, Role, EditorAbs, Roots, Types) -> Option<usize>`:
//!   returns the recorded installed count when `Out` already matches the
//!   desired package.json, manifest role/editor/roots, root packages and (for
//!   `development`) generated stubs/tsconfig.
//!
//! ## Limits
//!
//! - Reads files only; any unreadable or malformed file yields `None`
//!   (rebuild).

/// Returns the recorded installed count when `Out` already matches the desired
/// package.json, manifest role/editor/roots, root packages and (for
/// `development`) generated stubs/tsconfig.
pub(in super::super) fn Fn(
	Out:&Path,

	OutPackage:&serde_json::Value,

	Role:&str,

	EditorAbs:&Path,

	Roots:&BBTreeMap<String, String>,

	Types:&[String],
) -> Option<usize> {

	if &{
		let Eliminated:serde_json::Value =
			JSON::Parse::Fn(&File::Read::Fn(&Out.join("package.json")).ok()?)
				.ok()?;

		Eliminated
	} != OutPackage
	{
		return None;
	}

	let Manifest:serde_json::Value =
		JSON::Parse::Fn(&File::Read::Fn(&Out.join("Manifest.json")).ok()?)
			.ok()?;

	if Manifest["role"].as_str()? != Role {
		return None;
	}

	if Manifest["editor"].as_str()? != EditorAbs.to_string_lossy().as_ref() {
		return None;
	}

	if Manifest["roots"] != serde_json::to_value(Roots).ok()? {
		return None;
	}

	if Roots.keys().any(|Name| !super::Root_Present::Fn(Out, Name)) {
		return None;
	}

	if Role == "development" {
		if File::Read::Fn(&Out.join("Stubs.d.ts")).ok()? != super::Stubs::Fn() {
			return None;
		}

		if {
			let Eliminated:serde_json::Value = JSON::Parse::Fn(
				&File::Read::Fn(&Out.join("tsconfig.json")).ok()?,
			)
			.ok()?;

			Eliminated
		} != super::super::Development_Tsconfig::Fn(EditorAbs, Types)

		{
			return None;
		}
	}

	Manifest["installed"].as_u64().map(|Count| Count as usize)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use Hosted::{File, JSON};
