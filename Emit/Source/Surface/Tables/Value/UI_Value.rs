//! # Emit::Tables::Value::UI_Value: Composes one UI scenario row as a typed inline object value
//!
//! ## Contract
//!
//! - Leaf `Value::UI_Value` of `Emit::Tables`; the parent router contract
//!   applies.

/// Composes one UI scenario row as a typed inline object value.
pub(crate) fn Fn(Row:&UIRow) -> Syntactic::TypeScript::Model::Value::Enum {

	let mut Fields:Vec<(String, Value)> =
		vec![("command".to_string(), Value::String(Row.Command.clone()))];

	if let Some(Container) = &Row.Container {
		Fields
			.push(("container".to_string(), Value::String(Container.clone())));
	}

	Fields.push(("id".to_string(), Value::String(Row.ID.clone())));

	Fields.push(("kind".to_string(), Value::String(Row.Kind.clone())));

	if let Some(Menu) = &Row.Menu {
		Fields.push(("menu".to_string(), Value::String(Menu.clone())));
	}

	if let Some(Title) = &Row.Title {
		Fields.push(("title".to_string(), Value::String(Title.clone())));
	}

	if let Some(View) = &Row.View {
		Fields.push(("view".to_string(), Value::String(View.clone())));
	}

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	// UI rows carry optional `container`/`menu`/`title`/`view` members, so the
	// row uses the optional-key object variant the model exempts from the
	// cross-element key-set check.
	Value::InlineObject_Optional(Fields)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::Row::UIRow::Struct as UIRow;
