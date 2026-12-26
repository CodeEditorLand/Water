//! # Coverage::Test::Coverage::Support::Text::Sorted: Sorted

//! ## Contract
//!
//! - Leaf `Support::Text::Sorted` of `Coverage::Test::Coverage`; the parent
//!   router contract applies.

/// Whether `Items` is in non-decreasing order.
pub fn Fn(Items:&[String]) -> bool {

	Items.windows(2).all(|Pair| Pair[0] <= Pair[1])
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
