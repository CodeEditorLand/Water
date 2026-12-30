//! # Core::Surface::Union::Union_Declared_All: declared union all dictionary
//!
//! ## Contract
//!
//! - `Fn(Model, Dictionary) -> BBTreeSet<Surface::Type>`: declared surfaces
//!   union every dictionary surface (aliases included).
//!
//! ## Limits
//!
//! - Delegates to `Schema::Declared::Fn` and `Union::Fn`.

/// Declared surfaces union every dictionary surface (aliases included).
pub fn Fn(
	Model:&Model,

	Dictionary:&BBTreeSet<Surface::Type>,
) -> BBTreeSet<Surface::Type> {

	super::Union::Fn(&crate::Surface::Schema::Declared::Fn(Model), Dictionary)
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
