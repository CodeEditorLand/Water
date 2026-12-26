//! # Core::Surface::Union::Union_Declared: declared union dictionary surfaces
//!
//! ## Contract
//!
//! - `Fn(Model, Dictionary) -> BBTreeSet<Surface::Type>`: declared surfaces for
//!   normalization: exact schema declared names union the exact
//!   `Dictionary.json` surfaces, deduplicated and sorted. Dictionary surfaces
//!   aliasing a schema callable method are excluded.
//!
//! ## Limits
//!
//! - Delegates alias detection to `Dictionary::Aliases::Fn`.

/// Declared surfaces for normalization: exact schema declared names union the
/// exact `Dictionary.json` surfaces, deduplicated and sorted. Dictionary
/// surfaces aliasing a schema callable method are excluded.
pub fn Fn(
	Model:&Model,

	Dictionary:&BBTreeSet<Surface::Type>,
) -> BBTreeSet<Surface::Type> {

	let Aliases = crate::Surface::Dictionary::Aliases::Fn(Model, Dictionary);

	let mut Out = crate::Surface::Schema::Declared::Fn(Model);

	Out.extend(
		Dictionary.iter().filter(|Name| !Aliases.contains(*Name)).cloned(),
	);

	Out
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
