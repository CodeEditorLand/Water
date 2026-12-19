//! # Addon::Path: the addon's own path
//!
//! ## What this is
//!
//! `DlInfo` anchored on `Install`, i.e. `.../probe.node`.
//!
//! ## What it refuses
//!
//! - Nothing: an unresolved path is the empty string.

/// Returns this addon's absolute path, as `probe.node` when the cdylib was
/// loaded directly (so children can `--require` it).
pub fn Fn() -> String {
	let Path = crate::DlInfo::Fn(
		crate::Install::Fn as *const () as *const std::os::raw::c_void,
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
