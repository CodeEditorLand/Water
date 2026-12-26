//! # Emit::Cocoon::Protocol::Read_Protocol: Reads `proxyOrder` shape names and `shapeMethods` method lists
//!
//! ## Contract
//!
//! - Leaf `Protocol::Read_Protocol` of `Emit::Cocoon`; the parent router
//!   contract applies.

/// Reads `proxyOrder` shape names and `shapeMethods` method lists.
pub(crate) fn Fn(WaterDir:&Path) -> Result<Vec<(String, Vec<String>)>, String> {

	let Value = Read_JSON(WaterDir, "Protocol.json", "Protocol")?;

	let Order = Value
		.get("proxyOrder")
		.and_then(Value::as_array)
		.ok_or_else(|| "Protocol_Invalid:proxyOrder".to_string())?;

	let Methods = Value
		.get("shapeMethods")
		.and_then(Value::as_object)
		.ok_or_else(|| "Protocol_Invalid:shapeMethods".to_string())?;

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Shapes:Vec<(String, Vec<String>)> = Vec::new();

	for Item in Order {
		let Shape = Item
			.as_str()
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| "Protocol_Invalid:proxyOrder.row".to_string())?
			.to_string();

		if !Seen.insert(Shape.clone()) {
			return Err(format!("Protocol_Invalid:duplicate:{}", Shape));
		}

		let mut Names:BBTreeSet<String> = BBTreeSet::new();

		if let Some(List) = Methods.get(&Shape) {
			let Items = List
				.as_array()
				.ok_or_else(|| format!("Protocol_Invalid:methods:{}", Shape))?;

			for Method in Items {
				if !Names.insert(
					Method
						.as_str()
						.filter(|Item| Item.starts_with('$') && Item.len() > 1)
						.ok_or_else(|| {
							format!("Protocol_Invalid:method:{}", Shape)
						})?
						.to_string(),
				) {
					return Err(format!(
						"Protocol_Invalid:duplicate_method:{}",

						Shape
					));
				}
			}
		}

		Shapes.push((Shape, Names.into_iter().collect()));
	}

	if Shapes.is_empty() {
		return Err("Protocol_Invalid:empty_proxyOrder".into());
	}

	Shapes.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Shapes)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::Cocoon::Protocol::Read_JSON::Fn as Read_JSON;
