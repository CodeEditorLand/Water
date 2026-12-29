//! # Test::CLI: the parser accepts the declared spellings
//!
//! ## Contract
//!
//! - `every_verb_is_listed_in_help`: `Root::Struct::command()` lists every verb
//!   the enum declares.
//! - `flow_parses_live_flag`, `flow_live_defaults_off`,
//!   `flow_parses_live_with_max_passes`: the `Flow` verb parses `--Editor`,
//!   `--WaterDir`, `--MaxPasses` and `--Live` with the declared defaults.
//! - `oracle_parses_editor_and_water_dir`: the `Oracle` verb parses `--Editor`
//!   and `--WaterDir`.
//! - `route_parses_water_dir`, `route_promote_flag_parses`: the `Route` verb
//!   parses `--WaterDir` and `--Promote`.
//! - `corroborate_parses_water_dir`: the `Corroborate` verb parses
//!   `--WaterDir`.
//! - `route_state_parses_water_dir`: the `RouteState` verb parses `--WaterDir`.
//! - `routes_parses_water_dir`: the `Routes` verb parses `--WaterDir`.
//! - `dictionary_parses_water_dir`, `surface_table_parses_water_dir`: the
//!   `Dictionary` and `SurfaceTable` verbs parse `--WaterDir`.
//! - `lowercase_verb_is_refused`: a lowercase verb spelling fails the parse.
//! - `refuses_frozen_generation_verbs`,
//!   `allows_read_only_emit_check_and_other_verbs` and
//!   `refuses_before_dispatch_without_writing`: the generation freeze refuses
//!   `Emit` without `--Check`, `Flow` and `Harness` before dispatch, keeps
//!   `Emit --Check` and the other verbs allowed, and writes nothing on refusal.
//!
//! ## Limits
//!
//! - Parses the declared spellings; the freeze tests exercise only the refusal
//!   boundary and never dispatch a generator.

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

#[path = "CLI/Parser.rs"]
pub mod Parser;

#[path = "CLI/Freeze.rs"]
pub mod Freeze;

#[path = "CLI/Flow.rs"]
pub mod Flow;

#[path = "CLI/Route.rs"]
pub mod Route;

#[path = "CLI/Verbs.rs"]
pub mod Verbs;
