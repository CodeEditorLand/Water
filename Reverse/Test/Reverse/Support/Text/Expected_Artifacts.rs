//! # Reverse::Test::Reverse::Support::Text::Expected_Artifacts: Expected_Artifacts

//! ## Contract
//!
//! - Leaf `Support::Text::Expected_Artifacts` of `Reverse::Test::Reverse`; the
//!   parent router contract applies.

/// The canonical reverse-pass artifact paths pinned as typed constants.
pub const ARTIFACTS:&[&str] = &[
	"Reverse/Mountain/Generated/Matrix.rs",

	"Reverse/Mountain/Generated/Module.rs",

	"Reverse/Mountain/Generated/completionProvider.rs",

	"Reverse/Mountain/Generated/hoverProvider.rs",

	"Reverse/Mountain/Generated/registerDefinitionProvider.rs",

	"Reverse/Mountain/Generated/registerHoverProvider.rs",

	"Reverse/Mountain/Generated/setNotebookTypeResolver.rs",
];

/// Sorted reverse-pass artifact paths as owned strings.
pub fn Fn() -> Vec<String> {

	ARTIFACTS.iter().map(|Item| (*Item).to_string()).collect()
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use Reverse::Identity::{
	Aliases,
	Callable,
	Declared,
	Gate,
	Normalize,
	Preferred,
	Status,
	Symbols,
	Union,
};

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
