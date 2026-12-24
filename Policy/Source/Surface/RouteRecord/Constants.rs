//! # Policy::Surface::RouteRecord::Constants: route dimension and spec tables
//!
//! ## Contract
//!
//! - `Shells`, `Workbenches`, `Extension_Hosts` and `Transports` are the core
//!   route dimension values.
//! - `Invariants` holds the invariant rule texts validated for every
//!   combination and emitted into the product route table.
//! - `Presets`, `Profiles` and `Overlays` mirror the Mountain `Route.rs` tables
//!   (`PRESETS` 23, `PROFILES` 39, `OVERLAYS` 13).
//!
//! ## Limits
//!
//! - The tables are explicit constants; they do not read Mountain sources at
//!   runtime.

pub mod Shells;

pub mod Workbenches;

pub mod Extension_Hosts;

pub mod Transports;

pub mod Invariants;

pub mod Presets;

pub mod Profiles;

pub mod Overlays;
