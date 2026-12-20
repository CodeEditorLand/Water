//! # Water::Library: Water Element crate root
//!
//! ## Contract
//!
//! - Declares the Water modules: model (`Atom`, `Port`, `Role`, `Wire`,
//!   `Weave`, `Fabric`), unit (`Tile`, `State`, `Layer`, `LayerKind`, `Seep`),
//!   repository (`Repository`), process (`Splash`), profile (`Event`,
//!   `Profile`) and demo (`Example`).
//! - Re-exports the generator and probe crates under their `Water::*` names:
//!   `Map::Map`, `Surface::Surface`, `Emit::Emit`, `Shock::Shock`,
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

/// The unit of information.
pub mod Atom;

/// The parser tree and the dispatch.
pub mod CLI;

pub use Hosted::{Code, File, JSON, Walk};

/// Development mechanism unit (working row).
pub mod Wafer;

pub use Shock::Shock;
pub use Emit::Emit;
pub use Environment::Environment;

/// One observed call.
pub mod Event;

/// Miniature VS Code-like fabric and one loop pass.
pub mod Example;

/// Parsed, technology-agnostic graph.
pub mod Fabric;

/// One gap row.
pub mod Gap;

/// Middleware row over a tile.
pub mod Layer;

pub use Map::Map;

/// Middleware kinds.
pub mod LayerKind;

/// In/out point of the Fabric.
pub mod Port;

/// Applies the Node patch with git2.
pub mod Node;

/// Rules-as-data for mechanical promotion.
pub mod Promoter;

/// Measured in/out per port.
pub mod Profile;

/// Evidence row of a transition.
pub mod Receipt;

/// One loop pass summary.
pub mod Report;

/// Files and redb repository.
pub mod Repository;

/// Port roles.
pub mod Role;

/// Sha256 digest helper.
pub mod Seal;

/// One traversal of a wire.
pub mod Seep;

/// The repository-agnostic process.
pub mod Splash;

/// Tile state machine states.
pub mod State;

/// The preserved unit (what lands).
pub mod Tile;

pub use Surface::Surface;

/// Tokenising and plural-tolerant token comparison.
pub mod Token;

pub use Typecheck::Typecheck;

/// Splits a comma-separated target list.
pub mod Target;

/// VS Code repository adapter.
pub mod VSCode;

/// One technology assignment per port.
pub mod Weave;

/// Directed edge between ports.
pub mod Wire;

/// Water Element version from `CARGO_PKG_VERSION`.
pub const Version:&str = env!("CARGO_PKG_VERSION");
