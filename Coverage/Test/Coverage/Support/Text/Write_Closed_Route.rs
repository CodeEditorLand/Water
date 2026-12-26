//! # Coverage::Test::Coverage::Support::Text::Write_Closed_Route: Write_Closed_Route

//! ## Contract
//!
//! - Leaf `Support::Text::Write_Closed_Route` of `Coverage::Test::Coverage`;
//!   the parent router contract applies.

/// Writes the minimal Water fixture whose route partition is closed: every
/// route-declared surface is observed, with zero gap and zero unmatched.
pub fn Fn(Dir:&Path) {

	crate::Support::Model::Write_Schema::Fn(Dir);

	crate::Support::Model::Write_Dictionary::Fn(Dir);

	crate::Support::Model::Write_Map::Fn(Dir);

	crate::Support::Fixture::Write_Events::Fn(
		Dir,

		&[
			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use tempfile::TempDir;

use Coverage::Coverage;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
