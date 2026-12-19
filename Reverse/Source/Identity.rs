//! # Reverse::Identity: surface identity delegates
//!
//! ## What this is
//!
//! Declares the surface identity children that delegate to
//! `Core::Surface`: declared, callable and symbol sets, aliases, union,
//! normalization, status and the naming gate.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   refusals.

/// Dictionary aliases of schema callables.
pub mod Aliases;

/// Schema callable surfaces.
pub mod Callable;

/// Declared surfaces.
pub mod Declared;

/// Naming gate.
pub mod Gate;

/// Exact 1:1 port normalization.
pub mod Normalize;

/// Schema-first normalization.
pub mod Preferred;

/// Per-surface status.
pub mod Status;

/// Every exact declared symbol.
pub mod Symbols;

/// Declared union for normalization.
pub mod Union;
