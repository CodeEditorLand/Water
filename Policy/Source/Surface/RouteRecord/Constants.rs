//! # Policy::Surface::RouteRecord::Constants: route dimension and spec tables
//!
//! ## Contract
//!
//! - `Shells`, `Workbenches`, `Extension_Hosts` and `Transports` are the core
//!   route dimension values.
//! - `Invariants` holds the invariant rule texts validated for every
//!   combination and emitted into the product route table.
//! - `Presets`, `Profiles` and `Overlays` re-export Common's authored
//!   `Domain::Route` tables (`PRESETS` 23, `PROFILES` 39, `OVERLAYS` 13);
//!   Mountain, Vine and Water no longer keep parallel copies.
//!
//! ## Limits
//!
//! - The dimension and invariant tables are explicit constants; the route
//!   record tables are compile-time re-exports of Common.

#[path = "Constants/Shells.rs"]
pub mod Shells;

#[path = "Constants/Workbenches.rs"]
pub mod Workbenches;

#[path = "Constants/Extension_Hosts.rs"]
pub mod Extension_Hosts;

#[path = "Constants/Transports.rs"]
pub mod Transports;

#[path = "Constants/Invariants.rs"]
pub mod Invariants;

#[path = "Constants/Presets.rs"]
pub mod Presets;

#[path = "Constants/Profiles.rs"]
pub mod Profiles;

#[path = "Constants/Overlays.rs"]
pub mod Overlays;
