//! # Addon::Probe::Path: the addon's own path
//!
//! ## Contract
//!
//! - `Fn() -> String`: anchors `DlInfo::Fn::Fn` on `Install::Fn`, returns the
//!   path when it already ends in `.node`, otherwise returns the sibling
//!   `probe.node` path when that file exists, and falls back to the resolved
//!   path.
//! - Refuses nothing at this level: an unresolved loaded-image path is returned
//!   as the empty string (mechanism: fallback `String`).
//!
//! ## Limits
//!
//! - Does not guarantee the returned path exists or is the loaded addon; when
//!   `DlInfo` yields a non-`.node` path without an existing sibling
//!   `probe.node`, it returns that raw path.
//! - Does not create or copy `probe.node`.

/// Returns this addon's resolved path, preferring a `.node` path or an
/// existing sibling `probe.node` (so children can `--require` it).
pub fn Fn() -> String {

	let Path = crate::Probe::DlInfo::Fn::Fn(
		crate::Exports::Install::Fn as *const () as *const std::os::raw::c_void,
	);

	if Path.ends_with(".node") {
		return Path;
	}

	if let Some(Candidate) =
		std::path::Path::new(&Path).parent().map(|Item| Item.join("probe.node"))

	{
		if Candidate.exists() {
			return Candidate.to_string_lossy().to_string();
		}
	}

	Path
}
