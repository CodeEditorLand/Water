//! # Surface::Surface::Source::Protocol_Shape_Methods: parse protocol shape methods
//!
//! ## Contract
//!
//! - `Fn(Editor) -> Result<BBTreeMap<String, Vec<String>>, String>`: reads
//!   every shape's exact `$` methods from
//!   `<Editor>/vs/workbench/api/common/extHost.protocol.ts`.
//!
//! ## Limits
//!
//! - Refuses an unreadable protocol file (`Source_Missing`) or a parse error.

/// Reads every shape's exact `$` methods from
/// `<Editor>/vs/workbench/api/common/extHost.protocol.ts`.
///
/// # Errors
///
/// Returns `Source_Missing` when the protocol file cannot be read, or a parse
/// error naming the path and every diagnostic.
pub(crate) fn Fn(
	Editor:&Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {

	let Protocol = Editor
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.protocol.ts");

	let Text = Hosted::File::Read::Fn(&Protocol)
		.map_err(|_| format!("Source_Missing: {}", Protocol.display()))?;

	let Inventory =
		Schema::Schema::Inventory::Parse::Protocol::Fn(&Text, &Protocol)?;

	Ok(Inventory.Shape_Methods)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
