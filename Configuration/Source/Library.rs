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
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; consumers keep working
//!   with the individual modules.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

pub mod Probe;

pub mod Atom;

pub mod Shock;

pub mod Event;

pub mod Example;

pub mod Fabric;

pub mod Gap;

pub mod Layer;

pub mod LayerKind;

pub mod Port;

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

pub mod VSCode;

pub mod Weave;

pub mod Wire;

/// Water Element version information.
pub const Version:&str = env!("CARGO_PKG_VERSION");
