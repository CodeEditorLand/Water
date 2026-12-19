//! # Script: the injected scripts, separate .ts files compiled by Rest
//!
//! ## Contract
//!
//! - Every JavaScript expression Water injects into a target MUST live in its
//!   own `.ts` file under `Script/<Name>/<Name>.ts`.
//! - Rest compiles each file at build time through `Compile::Probe!` into
//!   `Attach::Text` and `Drain::Text`.
//! - Shock supplies the JSON parameters only.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Attach`, `Call`, `Drain` and
//!   `Switch` own the implementation.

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

pub mod Attach;

pub mod Call;

pub mod Drain;

pub mod Switch;
