//! # Core::Input::Events::Rows: event row extraction
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Value>) -> Result<Vec<Value>, String>`: extracts event rows
//!   from a plain array, an object with `events`/`Events`, or an object with
//!   `drained[].events` when the flat key is absent.
//! - Refuses any other shape with `<path>: expected an array of events`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Rows are cloned verbatim; no field is validated or normalized here.

/// Extracts event rows from the drained shape (`{events, drained, targets}`),
/// a plain array, or `drained[].events` when the flat `events` key is absent.
///
/// # Errors
///
/// Returns `<path>: expected an array of events` for any other shape.
pub fn Fn(Path:&Path, Value:&Value) -> Result<Vec<Value>, String> {

	match Value {
		Value::Array(Items) => Ok(Items.clone()),

		Value::Object(Object) => {
			if let Some(Items) = Object
				.get("events")
				.or_else(|| Object.get("Events"))
				.and_then(|Item| Item.as_array())

			{
				return Ok(Items.clone());
			}

			if let Some(Drained) =
				Object.get("drained").and_then(|Item| Item.as_array())

			{
				let mut Out:Vec<Value> = Vec::new();

				for Entry in Drained.iter() {
					if let Some(Items) =
						Entry.get("events").and_then(|Item| Item.as_array())

					{
						Out.extend(Items.iter().cloned());
					}
				}

				return Ok(Out);
			}

			Err(format!("{}: expected an array of events", Path.display()))
		},

		_ => Err(format!("{}: expected an array of events", Path.display())),
	}
}

use std::path::Path;

use serde_json::Value;
