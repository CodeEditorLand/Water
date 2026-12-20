//! # ExamplePassthrough: record then pass through (and mock)
//!
//! ## Contract
//!
//! - Declares two probes over one struct (`Call::Struct`): a real upstream and
//!   a mock upstream.
//! - Each call MUST record an `Event` and pass the value through.
//! - Water promotes `Example/*` with the `passthrough` rule and produces `Tile`
//!   rows with `Provider: "Passthrough"`; the example observes itself.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Call`, `Pass` and `Run` own the
//!   implementation.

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

/// The parser tree and the dispatch.
pub mod CLI;

pub mod Pass;

pub mod Run;
