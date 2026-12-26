//! # ResearchKeys::Keys::Ledger::Schema: Schema
//!
//! ## Contract
//!
//! - Leaf `Schema` of `ResearchKeys::Keys::Ledger`; the parent router contract
//!   applies.

/// Reads Schema.json types, API functions and provider methods.
pub(in crate::Keys) fn Fn(
	WaterDir:&Path,

	Rows:&mut BTreeSet<Row>,
) -> Result<(), String> {

	const LABEL:&str = "Target/Schema.json";

	let Doc = Ledger::Read::Fn(WaterDir, "Schema.json")?;

	let Types = Ledger::Object::Fn(&Doc, "types", LABEL)?;

	let API = Ledger::Array::Fn(&Doc, "api", LABEL)?;

	let Methods = Ledger::Array::Fn(&Doc, "methods", LABEL)?;

	for (Family, Value) in Types {
		let Label = format!("{LABEL}: types.{Family}");

		let Items = Value.as_array().ok_or_else(|| {
			format!("Ledger_Malformed: {Label}: must be an array")
		})?;

		for Item in Items {
			Rows.insert(Row_Of::Fn(
				"API/Type",

				Item.as_str().ok_or_else(|| {
					format!("Ledger_Malformed: {Label}: must contain strings")
				})?,

				&format!("Target/Schema.json#types.{Family}"),

				"",

				"",

				"",
			));
		}
	}

	for (Index, Item) in API.iter().enumerate() {
		let Label = format!("{LABEL}: api[{Index}]");

		let Namespace = Ledger::Text::Fn(Item, "namespace", &Label)?;

		let Name = Ledger::Text::Fn(Item, "name", &Label)?;

		let Returns = Ledger::Text::Fn(Item, "returns", &Label)?;

		let Signature = API_Signature::Fn(Item, &Name, &Returns, &Label)?;

		Rows.insert(Row_Of::Fn(
			"API/Function",

			&format!("{Namespace}.{Name}"),

			"Target/Schema.json#api",

			&Namespace,

			&Name,

			&Signature,
		));
	}

	for (Index, Item) in Methods.iter().enumerate() {
		let Label = format!("{LABEL}: methods[{Index}]");

		let Namespace = Ledger::Text::Fn(Item, "namespace", &Label)?;

		let Name = Ledger::Text::Fn(Item, "name", &Label)?;

		let Signature = Ledger::Text::Fn(Item, "signature", &Label)?;

		let _ = Ledger::Array::Fn(Item, "targets", &Label)?;

		let Key = format!("{Namespace}.{Name}");

		Rows.insert(Row_Of::Fn(
			if Name.ends_with("Provider") {
				"API/Provider"
			} else {
				"API/Method"
			},

			&Key,

			"Target/Schema.json#methods",

			&Namespace,

			&Name,

			&Signature,
		));
	}

	Ok(())
}

use std::{collections::BTreeSet, path::Path};

use crate::{
	Keys::Row::{API_Signature, Row_Of},
	Ledger,
	Row::Row,
};
