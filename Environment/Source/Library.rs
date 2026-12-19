//! # WaterEnvironment::Library: the ephemeral environment crate root
//!
//! ## What this is
//!
//! The `Environment` provisioner lifted out of the Water Element so it builds
//! on its own: wipes an out directory, writes a minimal `package.json`,
//! installs with pnpm and records `Manifest.json` (roles, roots, installed
//! count) plus `tsconfig.json` + `Stubs.d.ts` for `development`. Water
//! re-exports it as `Water::Environment`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Environment` owns the
//!   refusals.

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

pub use Hosted::{File, JSON, Walk};

pub mod Environment;
