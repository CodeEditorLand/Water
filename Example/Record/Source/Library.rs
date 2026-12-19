//! # ExampleRecord: a recording probe with one single struct
//!
//! ## What this is
//!
//! The smallest example that observes itself: one struct (`Call::Struct`), one
//! observed call, one Water pass. Prints the `Tile::Struct` produced by the
//! loop so the shape of a Tile is visible end to end.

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

pub mod Call;

pub mod Run;
