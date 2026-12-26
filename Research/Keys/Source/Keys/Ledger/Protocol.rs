//! # ResearchKeys::Keys::Ledger::Protocol: Protocol
//!
//! ## Contract
//!
//! - Leaf `Protocol` of `ResearchKeys::Keys::Ledger`; the parent router
//!   contract applies.

/// Reads Protocol.json shapes, methods and proxy order.
pub(in crate::Keys) fn Fn(
	WaterDir:&Path,

	Rows:&mut BTreeSet<Row>,
) -> Result<(), String> {

	const LABEL:&str = "Target/Protocol.json";

	let Doc = Ledger::Read::Fn(WaterDir, "Protocol.json")?;

	let ShapeNames = Ledger::Strings::Fn(&Doc, "shapeNames", LABEL)?;

	let ShapeMethods = Ledger::Object::Fn(&Doc, "shapeMethods", LABEL)?;

	let ShapeSignatures = Ledger::Object::Fn(&Doc, "shapeSignatures", LABEL)?;

	let ProxyOrder = Ledger::Strings::Fn(&Doc, "proxyOrder", LABEL)?;

	let Name_Set:BTreeSet<String> = ShapeNames.iter().cloned().collect();

	for Shape in ShapeMethods {
		let Items = Shape.1.as_array().ok_or_else(|| {
			format!(
				"Ledger_Malformed: {LABEL}: `shapeMethods.{}` must be an array",

				Shape.0
			)
		})?;

		for Item in Items {
			if !Item.is_string() {
				return Err(format!(
					"Ledger_Malformed: {LABEL}: `shapeMethods.{}` must contain strings",

					Shape.0
				));
			}
		}
	}

	let mut Shapes:BTreeSet<String> = Name_Set.clone();

	for Shape in ShapeMethods.keys() {
		Shapes.insert(Shape.clone());
	}

	for Shape in ShapeSignatures.keys() {
		Shapes.insert(Shape.clone());
	}

	for Shape in &Shapes {
		let Source = if Name_Set.contains(Shape) {
			"Target/Protocol.json#shapeNames"
		} else if ShapeSignatures.contains_key(Shape) {
			"Target/Protocol.json#shapeSignatures"
		} else {
			"Target/Protocol.json#shapeMethods"
		};

		Rows.insert(Row_Of::Fn("RPC/Shape", Shape, Source, Shape, "", ""));
	}

	for Proxy in &ProxyOrder {
		Rows.insert(Row_Of::Fn(
			"RPC/Proxy",

			Proxy,

			"Target/Protocol.json#proxyOrder",

			Proxy,

			"",

			"",
		));
	}

	for (Shape, Value) in ShapeSignatures {
		let Label = format!("{LABEL}: shapeSignatures.{Shape}");

		let Methods = Ledger::Object::Fn(Value, "methods", &Label)?;

		for (Method_Key, Method_Value) in Methods {
			let Method_Label = format!("{Label}.methods.{Method_Key}");

			let Channel =
				Ledger::Text::Fn(Method_Value, "channel", &Method_Label)?;

			let Method =
				Ledger::Text::Fn(Method_Value, "method", &Method_Label)?;

			let _ = Channel;

			let Event = Ledger::Bool::Fn(Method_Value, "event", &Method_Label)?;

			let Register =
				Ledger::Bool::Fn(Method_Value, "register", &Method_Label)?;

			let Signature =
				Method_Signature::Fn(Method_Value, &Method, &Method_Label)?;

			Rows.insert(Row_Of::Fn(
				if Register {
					"RPC/Register"
				} else if Event {
					"RPC/Event"
				} else {
					"RPC/Method"
				},

				&Method,

				"Target/Protocol.json#shapeSignatures",

				Shape,

				&Method,

				&Signature,
			));
		}
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use serde_json::Value;

use crate::{
	Keys::Row::{Method_Signature, Row_Of},
	Ledger,
	Row::Row,
};
