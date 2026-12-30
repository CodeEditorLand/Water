//! # Parity::Parity::UI::Scenarios::Slashed: Slashed
//!
//! ## Contract
//!
//! - Leaf `Slashed` of `Parity::Parity::UI::Scenarios`; the parent router
//!   contract applies.

/// A path as portable serialized text: a Windows verbatim `\\?\` prefix is
/// dropped and separators are forward slashes on every host.
pub(in crate::Parity::Comparison::UI) fn Fn(Path:&Path) -> String {

	let Text = Path.to_string_lossy();

	let Plain = match Text.strip_prefix(r"\\?\UNC\") {
		Some(Rest) => format!(r"\\{}", Rest),

		None => Text.strip_prefix(r"\\?\").unwrap_or(Text.as_ref()).to_string(),
	};

	Hosted::Path::Slash::Fn(&Plain)
}

use std::path::Path;
