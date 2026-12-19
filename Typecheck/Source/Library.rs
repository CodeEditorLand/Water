//! # WaterTypecheck::Library: the tsrs type-check crate root
//!
//! ## What this is
//!
//! The `Typecheck` library lifted out of the Water Element so it builds on its
//! own: runs tsrs in-process against a directory's `tsconfig.json`. Water
//! re-exports it as `Water::Typecheck`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Typecheck` owns the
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

pub mod Typecheck;
