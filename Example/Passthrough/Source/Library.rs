//! # ExamplePassthrough: record then pass through (and mock)
//!
//! ## What this is
//!
//! Two probes over one struct (`Call::Struct`): a real upstream and a mock
//! upstream. Each call records an `Event` and passes the value through; Water
//! promotes `Example/*` with the `passthrough` rule and produces `Tile` rows
//! with `Provider: "Passthrough"`. The example observes itself too.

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

pub mod Pass;

pub mod Run;
