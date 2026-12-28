//! # Emit::Emit::Override_Root: authored override source directory
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&std::path::Path) -> std::path::PathBuf`: resolves the
//!   authored override source: `<WaterDir>/Override/Water` when it exists, else
//!   the sibling `<WaterDir>/../Override/Water` (the `Target` output layout
//!   beside the Water source tree), else the direct path.
//!
//! ## Limits
//!
//! - Returns the direct path even when it does not exist.

/// Resolves the authored override source: `<WaterDir>/Override/Water` when it
/// exists, else the sibling `<WaterDir>/../Override/Water` (the `Target`
/// output layout beside the Water source tree), else the direct path.
pub fn Fn(WaterDir:&std::path::Path) -> std::path::PathBuf {

	let Direct = WaterDir.join("Override").join("Water");

	if Direct.is_dir() {
		return Direct;
	}

	if let Some(Parent) = WaterDir.parent() {
		let Sibling = Parent.join("Override").join("Water");

		if Sibling.is_dir() {
			return Sibling;
		}
	}

	Direct
}
