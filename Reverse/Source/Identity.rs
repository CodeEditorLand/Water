//! # Reverse::Identity: surface identity delegates
//!
//! ## Contract
//!
//! - `Aliases` exposes dictionary aliases of schema callables.
//! - `Callable` exposes schema callable surfaces.
//! - `Declared` exposes declared surfaces.
//! - `Gate` checks emitted identifiers against the naming gate.
//! - `Normalize` and `Preferred` normalize ports to exact surfaces.
//! - `Status` classifies a surface as observed, emitted or declared-only.
//! - `Symbols` exposes every exact declared symbol.
//! - `Union` builds the declared union for normalization.
//!
//! ## Limits
//!
//! - Schema index: declaration file; children own their refusals and delegate
//!   to `Core::Surface`.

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
