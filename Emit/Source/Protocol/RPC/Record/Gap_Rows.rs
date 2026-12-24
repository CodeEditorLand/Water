//! # Emit::RPC::Record::Gap_Rows: Collects explicit gap rows for resolved `MainThread*Shape` rows that have no dispatch rows
//!
//! ## Contract
//!
//! - Leaf `Record::Gap_Rows` of `Emit::RPC`; the parent router contract applies.

/// Collects explicit gap rows for resolved `MainThread*Shape` rows that have
/// no dispatch rows.
pub(crate) fn Fn(
	Rows:&[Row],

	Shape_Methods:&BBTreeMap<String, Vec<String>>,

	Dispatch:&[Dispatch_Row],
) -> Vec<Gap_Row> {
	let Dispatched:BBTreeSet<&str> =
		Dispatch.iter().map(|Row| Row.Shape.as_str()).collect();

	let mut By_Surface:BBTreeMap<String, Gap_Row> = BBTreeMap::new();

	for Row in Rows {
		let Some((Shape, Method)) = Hosted::ExtHostRPC::Split::Fn(&Row.Surface)
		else {
			continue;
		};

		if Method.is_some()
			|| !Shape.starts_with("MainThread")
			|| Dispatched.contains(Shape.as_str())
		{
			continue;
		}

		let Reason = match Shape_Methods.get(&Shape) {
			None => "MissingShapeMethods",

			Some(Methods) if Methods.is_empty() => "EmptyShapeMethods",

			Some(_) => "NoDispatchRows",
		};

		By_Surface.insert(
			Row.Surface.clone(),
			Gap_Row {
				Surface:Row.Surface.clone(),
				Shape,
				Reason:Reason.to_string(),
			},
		);
	}

	By_Surface.into_iter().map(|(_, Row)| Row).collect()
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Record::Dispatch_Row::Struct as Dispatch_Row;
use crate::RPC::Record::Gap_Row::Struct as Gap_Row;
use crate::RPC::Row::Struct as Row;
