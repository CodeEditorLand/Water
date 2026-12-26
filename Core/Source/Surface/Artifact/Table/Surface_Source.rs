//! # Core::Surface::Artifact::Table::Surface_Source: render SurfaceTable.ts
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Entry]) -> Result<String, String>`: renders `SurfaceTable.ts`
//!   through the TypeScript machine, replacing only the `SURFACE_TABLE`
//!   initialiser with a typed `Model::Value::Enum` and typechecking the result.
//! - Refuses a machine failure as `SurfaceTable.ts:<error>` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads the authored skeleton from `Skeleton::Const`; it does not write the
//!   file.

/// Renders `SurfaceTable.ts` through the TypeScript machine.
pub(super) fn Fn(Rows:&[Entry]) -> Result<String, String> {

	use Syntactic::TypeScript::{Machine, Model::Value::Enum as Value};

	Machine::Entry::Run::Fn(Skeleton::Const, &{
		let Eliminated:[(String, Value); 1] = [(
			"SURFACE_TABLE".to_string(),

			Value::AsConst(Box::new(Value::Array({
				let Eliminated:Vec<Value> = Rows
					.iter()
					.map(|Row| {
						Value::InlineObject(vec![
							("declared".to_string(), Value::Bool(Row.Declared)),

							("id".to_string(), Value::String(Row.ID.clone())),

							(
								"kind".to_string(),

								Value::String(Row.Kind.As_Str().to_string()),
							),

							(
								"name".to_string(),

								Value::String(Row.Name.clone()),
							),

							(
								"namespace".to_string(),

								Value::String(Row.Namespace.clone()),
							),

							("observed".to_string(), Value::Bool(Row.Observed)),

							(
								"surface".to_string(),

								Value::String(Row.Surface.clone()),
							),
						])
					})
					.collect();

				Eliminated
			}))),
		)];

		Eliminated
	})
	.map_err(|Error| format!("SurfaceTable.ts:{Error}"))
}

use super::{super::Entry::Struct as Entry, Skeleton};
