//! # Core::Surface::Schema: schema-declared surfaces
//!
//! ## Contract
//!
//! - `Declared::Fn(Model)`: schema interface fields, interface methods and
//!   `Model.Methods` namespace methods, deduplicated and sorted.
//! - `Callable::Fn(Model)`: interface methods and namespace methods.
//! - `Fields::Fn(Model)`: interface fields (non-callable registry slots).
//! - `API::Fn(Model)`: exported `Model.API` functions keyed `Namespace.Name`.
//! - `Declared_All::Fn(Model)`: `Declared` plus exported API functions.
//! - `Symbols::Fn(Model)`: every exact schema name (declared surfaces,
//!   interface names and method targets).
//! - `Metadata::Fn(Model)`: schema-declared surfaces mapped to
//!   `Identity::Meta::Struct`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod API;

pub mod Callable;

pub mod Declared;

pub mod Declared_All;

pub mod Fields;

pub mod Metadata;

pub mod Symbols;
