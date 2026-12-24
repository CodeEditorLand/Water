//! # Reverse::Identity::Surface: surface enumeration delegates
//!
//! Router for the surface identity children; each child owns its contract.

/// Dictionary aliases of schema callables.
#[path = "Aliases.rs"]
pub mod Aliases;

/// Schema callable surfaces.
#[path = "Callable.rs"]
pub mod Callable;

/// Declared surfaces.
#[path = "Declared.rs"]
pub mod Declared;

/// Per-surface status.
#[path = "Status.rs"]
pub mod Status;

/// Every exact declared symbol.
#[path = "Symbols.rs"]
pub mod Symbols;

/// Declared union for normalization.
#[path = "Union.rs"]
pub mod Union;
