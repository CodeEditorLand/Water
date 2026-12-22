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
//!
//! ## Limits
//!
//! - Parses only; it dispatches no verb.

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

use std::path::PathBuf;

use clap::{CommandFactory, Parser};
use LibraryWater::CLI::{Root, Verb};

/// Every verb the enum declares is named in `--help`.
#[test]
fn every_verb_is_listed_in_help() {
	let Surface = Root::Struct::command();

	let Listed:Vec<String> = Surface
		.get_subcommands()
		.map(|Each| Each.get_name().to_string())
		.collect();

	for Expected in [
		"Demo",
		"VSCode",
		"Shock",
		"Switch",
		"Drain",
		"Map",
		"Dictionary",
		"SurfaceTable",
		"Emit",
		"Environment",
		"Typecheck",
		"Surface",
		"Schema",
		"Coverage",
		"Route",
		"Corroborate",
		"RouteState",
		"Routes",
		"Reverse",
		"Parity",
		"Flow",
		"Selfcheck",
		"Docs",
		"Node",
		"Harness",
		"NodeBuild",
		"Policy",
		"Oracle",
	] {
		assert!(
			Listed.contains(&String::from(Expected)),

			"`{Expected}` is missing from --help: {Listed:?}"
		);
	}
}

/// `Flow --Live` parses with the default pass cap.
#[test]
fn flow_parses_live_flag() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Flow",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",

		"--Live",
	])
	.expect("parse Flow --Live");

	match Parsed.Verb {
		Some(Verb::Enum::Flow { Editor, WaterDir, MaxPasses, Live }) => {
			assert_eq!(Editor, PathBuf::from("Editor"));

			assert_eq!(WaterDir, PathBuf::from("WaterDir"));

			assert_eq!(MaxPasses, 8);

			assert!(Live);
		},

		_ => panic!("expected Flow"),
	}
}

/// `Flow` without `--Live` parses with the default pass cap.
#[test]
fn flow_live_defaults_off() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Flow",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Flow");

	match Parsed.Verb {
		Some(Verb::Enum::Flow { MaxPasses, Live, .. }) => {
			assert_eq!(MaxPasses, 8);

			assert!(!Live);
		},

		_ => panic!("expected Flow"),
	}
}

/// `Flow --MaxPasses 1 --Live` parses both flags together.
#[test]
fn flow_parses_live_with_max_passes() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Flow",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",

		"--MaxPasses",

		"1",

		"--Live",
	])
	.expect("parse Flow --MaxPasses 1 --Live");

	match Parsed.Verb {
		Some(Verb::Enum::Flow { MaxPasses, Live, .. }) => {
			assert_eq!(MaxPasses, 1);

			assert!(Live);
		},

		_ => panic!("expected Flow"),
	}
}

/// `Oracle --Editor --WaterDir` parses both flags.
#[test]
fn oracle_parses_editor_and_water_dir() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Oracle",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Oracle");

	match Parsed.Verb {
		Some(Verb::Enum::Oracle { Editor, WaterDir }) => {
			assert_eq!(Editor, PathBuf::from("Editor"));

			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Oracle"),
	}
}

/// `Route --WaterDir` parses the water directory flag and defaults `--Promote`
/// to false.
#[test]
fn route_parses_water_dir() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Route",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Route");

	match Parsed.Verb {
		Some(Verb::Enum::Route { WaterDir, Promote }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));

			assert!(!Promote);
		},

		_ => panic!("expected Route"),
	}
}

/// `Route --WaterDir --Promote` parses the explicit promotion flag.
#[test]
fn route_promote_flag_parses() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Route",

		"--WaterDir",

		"WaterDir",

		"--Promote",
	])
	.expect("parse Route --Promote");

	match Parsed.Verb {
		Some(Verb::Enum::Route { WaterDir, Promote }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));

			assert!(Promote);
		},

		_ => panic!("expected Route"),
	}
}

/// `Corroborate --WaterDir` parses the water directory flag.
#[test]
fn corroborate_parses_water_dir() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Corroborate",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Corroborate");

	match Parsed.Verb {
		Some(Verb::Enum::Corroborate { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Corroborate"),
	}
}

/// `RouteState --WaterDir` parses the water directory flag.
#[test]
fn route_state_parses_water_dir() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"RouteState",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse RouteState");

	match Parsed.Verb {
		Some(Verb::Enum::RouteState { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected RouteState"),
	}
}

/// `Routes --WaterDir` parses the water directory flag.
#[test]
fn routes_parses_water_dir() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Routes",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Routes");

	match Parsed.Verb {
		Some(Verb::Enum::Routes { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Routes"),
	}
}

/// `Dictionary --WaterDir` parses the water directory flag.
#[test]
fn dictionary_parses_water_dir() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Dictionary",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Dictionary");

	match Parsed.Verb {
		Some(Verb::Enum::Dictionary { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Dictionary"),
	}
}

/// `SurfaceTable --WaterDir` parses the water directory flag.
#[test]
fn surface_table_parses_water_dir() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"SurfaceTable",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse SurfaceTable");

	match Parsed.Verb {
		Some(Verb::Enum::SurfaceTable { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected SurfaceTable"),
	}
}

/// A lowercase verb spelling is refused by the parser.
#[test]
fn lowercase_verb_is_refused() {

	assert!(
		Root::Struct::try_parse_from([
			"Water",

			"flow",

			"--Editor",

			"Editor",

			"--WaterDir",

			"WaterDir",
		])
		.is_err(),

		"a lowercase verb must not parse"
	);
}
