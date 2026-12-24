//! # LibraryWater::Library: Water Element crate root
//!
//! ## Contract
//!
//! - Declares five category routers: `Model` (`Atom`, `Fabric`, `Port`,
//!   `Role`, `Weave`, `Wire`), `Unit` (`Tile`, `State`, `Layer`, `LayerKind`,
//!   `Seep`, `Wafer`, `Receipt`, `Gap`), `Measure` (`Event`, `Profile`,
//!   `Report`), `Runtime` (`Splash`, `Example`, `Node`, `Promoter`,
//!   `Repository`, `VSCode`) and `Interface` (`CLI`, `Export`, `Target`,
//!   `Token`, `Seal`).
//! - Re-exports every module at the crate root (`Atom`, `CLI`, `Wafer`,
//!   `Event`, `Example`, `Fabric`, `Export`, `Gap`, `Layer`, `LayerKind`,
//!   `Port`, `Node`, `Promoter`, `Profile`, `Receipt`, `Report`, `Repository`,
//!   `Role`, `Seal`, `Seep`, `Splash`, `State`, `Tile`, `Token`, `Target`,
//!   `VSCode`, `Weave`, `Wire`) so existing `LibraryWater::<Module>` paths
//!   stay stable.
//! - Re-exports the generator and probe crates under their `LibraryWater::*`
//!   names: `Map::Map`, `Surface::Surface`, `Emit::Emit`, `Shock::Shock`,
//!   `Environment::Environment`, `Typecheck::Typecheck`, and `Hosted::{Code,
//!   File, JSON, Walk}`.
//! - `Version:&str`: `CARGO_PKG_VERSION` of the Water crate.
//! - Refuses nothing at this level: declaration file; each module owns its
//!   contract (mechanism: module boundary).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Splash::Run` owns the loop pass
//!   and each child module owns its contract.
//! - Does not define behaviour beyond the module declarations, re-exports and
//!   the version constant.
//!
//! Schema index: this file declares its children and the `Version` constant.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// The parsed graph model: `Atom`, `Fabric`, `Port`, `Role`, `Weave`, `Wire`.
pub mod Model;

/// The unit rows and state machine: `Gap`, `Layer`, `LayerKind`, `Receipt`,
/// `Seep`, `State`, `Tile`, `Wafer`.
pub mod Unit;

/// Observed calls, profiles and pass reports: `Event`, `Profile`, `Report`.
pub mod Measure;

/// The loop, adapter and repository process: `Example`, `Node`, `Promoter`,
/// `Repository`, `Splash`, `VSCode`.
pub mod Runtime;

/// The CLI and export interface: `CLI`, `Export`, `Seal`, `Target`, `Token`.
pub mod Interface;

/// Water Element version from `CARGO_PKG_VERSION`.
pub const Version:&str = env!("CARGO_PKG_VERSION");

pub use Model::{Atom, Fabric, Port, Role, Weave, Wire};

pub use Unit::{Gap, Layer, LayerKind, Receipt, Seep, State, Tile, Wafer};

pub use Measure::{Event, Profile, Report};

pub use Runtime::{Example, Node, Promoter, Repository, Splash, VSCode};

pub use Interface::{CLI, Export, Seal, Target, Token};
