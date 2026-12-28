//! # Core::Surface::Schema::Declared_All: declared surfaces plus API
//!
//! ## Contract
//!
//! - `Fn(Model) -> BBTreeSet<Surface::Type>`: declared surfaces plus exported
//!   API functions.
//!
//! ## Limits
//!
//! - Delegates to `Declared::Fn` and `API::Fn`; no extra filtering.

/// Declared surfaces plus exported API functions.
pub fn Fn(Model:&Model) -> BBTreeSet<Surface::Type> {

	let mut Out = super::Declared::Fn(Model);

	Out.extend(super::API::Fn(Model));

	Out
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
