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
//! ## Categories
//!
//! - `Surface` groups the surface enumeration delegates: `Aliases`, `Callable`,
//!   `Declared`, `Status`, `Symbols` and `Union`.
//! - `Resolve` groups the normalization and gate delegates: `Gate`, `Normalize`
//!   and `Preferred`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Identity::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Schema index: declaration file; children own their refusals and delegate
//!   to `Core::Surface`.

pub mod Surface;

pub mod Resolve;

pub use Surface::*;

pub use Resolve::*;
