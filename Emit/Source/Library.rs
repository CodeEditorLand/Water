//! # Emit::Library: the generated-tree emitter crate root
//!
//! ## Contract
//!
//! - Declares `Cocoon`, `Emit`, `Escape`, `Gate`, `Readme`, `RPC`, `Route`,
//!   `Summary`, `SurfaceTree`, `Tables`, `Tree`, `Vine`, `Wind` and `Write` and
//!   re-exports `Hosted::{Code, File, Walk}`.
//! - `MUST` build as a standalone crate: `Emit::Fn` reads
//!   `<WaterDir>/Map/Mountain.json`, gates every emitted row against
//!   `RouteState.json` (`Gate::Require`) before any write, and writes
//!   Mountain's `Configuration/Generated/Water/` tree (`Surfaces.rs`,
//!   `Contract.rs`, `RPC.rs` for `ExtHostRPC/*` handler rows plus
//!   `Protocol.json`-derived method and `MainThread*Shape` dispatch rows,
//!   per-surface defaults and indexes) plus the `Generated/Water` and
//!   `Override/Water` overlays and the sorted
//!   `Configuration/Override/Water/Surfaces.rs` authored-row mirror, and writes
//!   Vine's `Configuration/Generated/{RPC,Module}.rs` and `Water.proto` when a
//!   sibling Vine tree exists; it also writes the Water-owned route summary
//!   ledger `Summary.json` beside the resolved `RouteState.json` when routes
//!   are present.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Emit` owns the refusals
//!   (`Map_Missing`, `Dictionary_Missing`, `Non_Schema_Surface`) and `Gate`
//!   owns `RouteState_Missing`, `RouteState_Invalid` and `Non_Product_Surface`.
//! - Water's Configuration and Core crate roots re-export `Emit::Emit`.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

pub mod Cocoon;
pub mod Emit;
pub mod Escape;
pub mod Gate;
pub mod Readme;
pub mod RPC;
pub mod Route;
pub mod Summary;
pub mod SurfaceTree;
pub mod Tables;
pub mod Tree;
pub mod Vine;
pub mod Wind;
pub mod Write;
