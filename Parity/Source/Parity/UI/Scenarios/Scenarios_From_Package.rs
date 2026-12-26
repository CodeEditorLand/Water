//! # Parity::Parity::UI::Scenarios::Scenarios_From_Package: Scenarios From Package
//!
//! ## Contract
//!
//! - Leaf `Scenarios_From_Package` of `Parity::Parity::UI::Scenarios`; the
//!   parent router contract applies.

/// Builds deterministic scenarios from `contributes.commands`, `menus` and
/// `views`.
pub fn Fn(Package:&Value) -> Vec<Value> {

	let Contributes =
		Package.get("contributes").cloned().unwrap_or_else(|| json!({}));

	let mut Out:Vec<Value> = Vec::new();

	if let Some(Commands) =
		Contributes.get("commands").and_then(Value::as_array)

	{
		for Item in Commands.iter() {
			let Command = Item
				.get("command")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if Command.is_empty() {
				continue;
			}

			Out.push(json!({
				"Command": Command,
				"Id": format!("command:{Command}"),
				"Kind": "command",
				"Title": Item
				.get("title")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),
			}));
		}
	}

	if let Some(Menus) = Contributes.get("menus").and_then(Value::as_object) {
		for (Location, Items) in Menus.iter() {
			let Some(Items) = Items.as_array() else {
				continue;
			};

			for Item in Items.iter() {
				let Command = Item
					.get("command")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if Command.is_empty() {
					continue;
				}

				Out.push(json!({
					"Command": Command,
					"Id": format!("menu:{Location}:{Command}"),
					"Kind": "menu",
					"Menu": Location,
					"Title": Item
						.get("when")
						.and_then(Value::as_str)
						.unwrap_or(""),
				}));
			}
		}
	}

	if let Some(Views) = Contributes.get("views").and_then(Value::as_object) {
		for (Container, Items) in Views.iter() {
			let Some(Items) = Items.as_array() else {
				continue;
			};

			for Item in Items.iter() {
				let ID = Item.get("id").and_then(Value::as_str).unwrap_or("");

				if ID.is_empty() {
					continue;
				}

				Out.push(json!({
					"Command": format!("workbench.view.extension.{Container}"),
					"Container": Container,
					"Id": format!("view:{Container}:{ID}"),
					"Kind": "view",
					"Title": Item.get("name").and_then(Value::as_str).unwrap_or(""),
					"View": ID,
				}));
			}
		}
	}

	Out.sort_by(|Left, Right| {
		Left.get("Id")
			.and_then(Value::as_str)
			.cmp(&Right.get("Id").and_then(Value::as_str))
	});

	Out
}

use serde_json::{Value, json};
