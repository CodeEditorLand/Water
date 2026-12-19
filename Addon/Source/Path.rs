//! # Addon::Path: the addon's own path
//!
//! ## What this is
//!
//! `DlInfo` anchored on `Install`, i.e. `.../probe.node`.
//!
//! ## What it refuses
//!
//! - Nothing: an unresolved path is the empty string.

/// Returns this addon's absolute path.
pub fn Fn() -> String {
	crate::DlInfo::Fn(crate::Install::Fn as *const () as *const std::os::raw::c_void)
}
