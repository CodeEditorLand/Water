//! # Surface::Surface::Map: map derivation and register-method resolution
//!
//! ## Contract
//!
//! - `Map_Of::Fn(Model, Variants)`: derives the exact field -> surface map
//!   using `Variant_Fields::Fn`.
//! - `Map_With::Fn(Model, Variants, Pairs)`: derives the map from an explicit
//!   variant -> field table.
//! - `Resolve_Method::Fn`, `Register_Name::Fn`, `Type_Argument::Fn`: resolve
//!   the exact `languages.register*Provider` method for a schema field.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Map_Of;

pub mod Map_With;

pub mod Register_Name;

pub mod Resolve_Method;

pub mod Type_Argument;
