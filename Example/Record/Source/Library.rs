//! # ExampleRecord: a recording probe with one single struct
//!
//! ## What this is
//!
//! The smallest example that observes itself: one struct (`Call::Struct`), one
//! observed call, one Water pass. Prints the `Tile::Struct` produced by the
//! loop so the shape of a Tile is visible end to end.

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

pub mod Call;

pub mod Run;
