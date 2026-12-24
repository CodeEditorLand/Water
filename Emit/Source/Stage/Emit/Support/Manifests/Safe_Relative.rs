//! # Emit::Emit::Support::Manifests::Safe_Relative: safe in-tree relative path check
//!
//! ## Contract
//!
//! - `Fn(Relative:&str) -> bool`: whether `Relative` is a safe in-tree
//!   relative path: every host path component is normal, so `..`, an absolute
//!   path or a drive/UNC prefix is refused. On Windows a backslash is a
//!   separator and is checked as one; on POSIX it is an ordinary filename
//!   character.
//!
//! ## Limits
//!
//! - Checks path components only; it does not check existence or symlinks.

/// Whether `Relative` is a safe in-tree relative path: every host path
/// component is normal, so `..`, an absolute path or a drive/UNC prefix is
/// refused. On Windows a backslash is a separator and is checked as one; on
/// POSIX it is an ordinary filename character.
pub(in super::super::super) fn Fn(Relative:&str) -> bool {
	!Relative.is_empty()
		&& std::path::Path::new(Relative)
			.components()
			.all(|Part| matches!(Part, std::path::Component::Normal(_)))
}
