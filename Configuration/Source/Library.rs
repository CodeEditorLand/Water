//! # Water::Library: Water Element crate root
//!
//! ## What this is
//!
//! The Water Element: the Splash repository and process. Declares the model
//! (`Atom`, `Port`, `Role`, `Wire`, `Weave`, `Fabric`), the unit (`Tile`,
//! `State`, `Layer`, `LayerKind`, `Seep`), the repository (`Repository`), the
//! process (`Splash`), the profile (`Event`, `Profile`), and the demo
//! (`Example`).
//!
//! The generators and probes live in their own crates and are re-exported here
//! under their historical `Water::*` names: `WaterMap::Map`,
//! `WaterSurface::Surface`, `WaterEmit::Emit`, `WaterShock::Shock`,
//! `WaterEnvironment::Environment`, `WaterTypecheck::Typecheck`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; consumers keep working
//!   with the individual modules.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

pub mod Atom;

pub use Hosted::{Code, File, JSON, Walk};

pub mod Wafer;

pub use WaterShock::Shock;
pub use WaterEmit::Emit;
pub use WaterEnvironment::Environment;

pub mod Event;

pub mod Example;

pub mod Fabric;

pub mod Gap;

pub mod Layer;

pub use WaterMap::Map;

pub mod LayerKind;

pub mod Port;

pub mod Node;

pub mod Promoter;

pub mod Profile;

pub mod Receipt;

pub mod Report;

pub mod Repository;

pub mod Role;

pub mod Seal;

pub mod Seep;

pub mod Splash;

pub mod State;

pub mod Tile;

pub use WaterSurface::Surface;

pub mod Token;

pub use WaterTypecheck::Typecheck;

pub mod Targets;

pub mod VSCode;

pub mod Weave;

pub mod Wire;

/// Water Element version information.
pub const Version:&str = env!("CARGO_PKG_VERSION");
