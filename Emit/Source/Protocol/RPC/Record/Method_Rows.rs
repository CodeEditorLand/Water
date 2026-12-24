//! # Emit::RPC::Record::Method_Rows: Collects method rows for resolved shapes from rows and `shapeMethods`
//!
//! ## Contract
//!
//! - Leaf `Record::Method_Rows` of `Emit::RPC`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Record::Method_Row::Struct as Method_Row;
use crate::RPC::Row::Struct as Row;
use crate::RPC::Side_Of::Fn as Side_Of;

/// Collects method rows for resolved shapes from rows and `shapeMethods`.
pub(crate) fn Fn(
	Rows:&[Row],

	Shape_Methods:&BBTreeMap<String, Vec<String>>,
) -> Vec<Method_Row> {
	let Grouped = Hosted::ExtHostRPC::Group::Fn(
		Rows.iter().map(|Row| Row.Surface.as_str()),
	);

	let mut By_Surface:BBTreeMap<String, Method_Row> = BBTreeMap::new();

	for (Shape, Explicit) in Grouped.iter() {
		let Side = Rows
			.iter()
			.find_map(|Row| {
				let (Row_Shape, Row_Method) =
					Hosted::ExtHostRPC::Split::Fn(&Row.Surface)?;

				if Row_Shape == *Shape && Row_Method.is_none() {
					Some(Row.Side.clone())
				} else {
					None
				}
			})
			.unwrap_or_else(|| Side_Of(Shape).to_string());

		let mut Names:BBTreeSet<String> = Explicit.iter().cloned().collect();

		for Name in Shape_Methods.get(Shape).into_iter().flatten() {
			if Name.starts_with('$') {
				Names.insert(Name.clone());
			}
		}

		for Name in Names {
			let Surface = format!("ExtHostRPC/{}/{}", Shape, Name);

			if Hosted::ExtHostRPC::Split::Fn(&Surface).is_none() {
				continue;
			}

			By_Surface.insert(
				Surface.clone(),
				Method_Row {
					Surface,
					Shape:Shape.clone(),
					Method:Name,
					Side:Side.clone(),
				},
			);
		}
	}

	By_Surface.into_iter().map(|(_, Row)| Row).collect()
}
