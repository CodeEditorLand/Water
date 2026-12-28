//! # Emit::RPC::Protocol_Methods: Reads `<WaterDir>/Protocol.json` `shapeMethods`; absent yields empty
//!
//! ## Contract
//!
//! - Leaf `Protocol_Methods` of `Emit::RPC`; the parent router contract
//!   applies.

/// Reads `<WaterDir>/Protocol.json` `shapeMethods`; absent yields empty.
///
/// # Errors
///
/// Returns `Protocol_Invalid:<reason>` when the file is not valid JSON or
/// `shapeMethods` is not an object of string arrays.
pub fn Fn(WaterDir:&Path) -> Result<BBTreeMap<String, Vec<String>>, String> {

	let Path = WaterDir.join("Protocol.json");

	let Some(Text) = Hosted::File::ReadOptional::Fn(&Path) else {
		return Ok(BBTreeMap::new());
	};

	let Value = Tabular::Record::JSON::Decode::Parse::Fn(&Text)
		.map_err(|Error| format!("Protocol_Invalid:{}", Error))?;

	let Some(Shape_Methods) = Value.get("shapeMethods") else {
		return Ok(BBTreeMap::new());
	};

	let Some(Object) = Shape_Methods.as_object() else {
		return Err("Protocol_Invalid:shapeMethods".to_string());
	};

	let mut Out:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for (Shape, Methods) in Object {
		let Some(List) = Methods.as_array() else {
			return Err(format!("Protocol_Invalid:shapeMethods:{}", Shape));
		};

		let mut Names:Vec<String> = Vec::new();

		for Item in List {
			let Some(Name) = Item.as_str() else {
				return Err(format!("Protocol_Invalid:shapeMethods:{}", Shape));
			};

			Names.push(Name.to_string());
		}

		Out.insert(Shape.clone(), Names);
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
