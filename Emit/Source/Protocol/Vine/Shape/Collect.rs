//! # Emit::Vine::Shape::Collect: Collects shape rows and explicit method rows keyed by exact shape name
//!
//! ## Contract
//!
//! - Leaf `Shape::Collect` of `Emit::Vine`; the parent router contract applies.

/// Collects shape rows and explicit method rows keyed by exact shape name.
pub(crate) fn Fn(Rows:&[Row]) -> Result<BBTreeMap<String, ShapeEntry>, String> {
	let mut By_Shape:BBTreeMap<String, ShapeEntry> = BBTreeMap::new();

	for Row in Rows {
		let Rest = Row
			.Surface
			.strip_prefix("ExtHostRPC/")
			.unwrap_or(Row.Shape.as_str());

		let mut Parts = Rest.split('/');

		let Shape = Parts.next().unwrap_or("");

		if Shape.is_empty() || !Valid_Identifier(Shape) {
			return Err(format!("Vine_Proto_Invalid:Shape:{}", Shape));
		}

		let Method = Parts.next();

		if Parts.next().is_some() {
			return Err(format!("Vine_Proto_Invalid:Surface:{}", Row.Surface));
		}

		match Method {
			None => {
				let Entry =
					By_Shape.entry(Shape.to_string()).or_insert_with(|| {
						ShapeEntry {
							Surface:format!("ExtHostRPC/{}", Shape),
							Shape:Shape.to_string(),
							Side:Row.Side.clone(),
							Methods:BBTreeSet::new(),
						}
					});

				if Entry.Side.is_empty() {
					Entry.Side = Row.Side.clone();
				}
			},

			Some(Method) => {
				if !Valid_Method(Method) {
					return Err(format!(
						"Vine_Proto_Invalid:Method:{}",
						Row.Surface
					));
				}

				By_Shape
					.entry(Shape.to_string())
					.or_insert_with(|| {
						ShapeEntry {
							Surface:format!("ExtHostRPC/{}", Shape),
							Shape:Shape.to_string(),
							Side:crate::RPC::Side_Of::Fn(Shape).to_string(),
							Methods:BBTreeSet::new(),
						}
					})
					.Methods
					.insert(Method.to_string());
			},
		}
	}

	Ok(By_Shape)
}

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use crate::RPC::Row::Struct as Row;

use crate::Vine::Shape::ShapeEntry::Struct as ShapeEntry;
use crate::Vine::Validate::Valid_Identifier::Fn as Valid_Identifier;
use crate::Vine::Validate::Valid_Method::Fn as Valid_Method;
