//! # Schema::Test::Schema::Write::API_Params_Map: API_Params_Map
//!
//! ## Contract
//!
//! - Leaf `Write::API_Params_Map` of `Schema::Test::Schema`; the parent router
//!   contract applies.

/// Asserts `API_Params` maps 123 keys and keeps the first overload's
/// parameters.
#[test]
fn Fn() {

	let Model = Schema::Parse::Fn_With_API::Fn(
		&crate::Support::Real_Features::Fn(),

		&crate::Support::Real_ExtHost::Fn(),

		&crate::Support::Real_Dts::Fn(),
	)
	.expect("schema with api parses");

	assert_eq!(Model.Interfaces.len(), 1);

	assert_eq!(Model.Interfaces[0].Fields.len(), 32);

	assert_eq!(Model.Interfaces[0].Methods.len(), 1);

	assert_eq!(Model.Methods.len(), 35);

	assert_eq!(Model.API.len(), 156);

	let Map = Schema::Operation::API_Params::Fn(&Model);

	assert_eq!(Map.len(), 123);

	let Execute = Map.get("commands.executeCommand").expect("executeCommand");

	assert_eq!(Execute.len(), 2);

	assert_eq!(Execute[0].Name, "command");

	assert_eq!(Execute[0].Type, "string");

	assert!(!Execute[0].Optional);

	assert_eq!(Execute[1].Name, "rest");

	assert_eq!(Execute[1].Type, "any[]");

	assert!(Execute[1].Optional);

	let Info = Map
		.get("window.showInformationMessage")
		.expect("showInformationMessage");

	assert_eq!(Info.len(), 2);

	assert_eq!(Info[0].Name, "message");

	assert!(!Map.contains_key("other.method"));
}

use std::path::{Path, PathBuf};

use Schema::Schema;
