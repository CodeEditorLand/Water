//! # LibraryExtension::Synthetic::Package::Languages_Methods: schema language methods
//!
//! ## Contract
//!
//! - `Fn(Model:&Model) -> Vec<&Method>`: returns the exact
//!   `languages.register*Provider` methods from the schema, in schema order.
//!
//! ## Limits
//!
//! - Reads the schema model only; no file I/O.

use Schema::Schema::Shape::Method::Struct as Method;
use Schema::Schema::Shape::Model::Struct as Model;

/// Returns the exact `languages.register*Provider` methods from the schema, in
/// schema order.
pub fn Fn(Model:&Model) -> Vec<&Method> {
	Model
		.Methods
		.iter()
		.filter(|Method| {
			Method.Namespace == "languages"
				&& Method.Name.starts_with("register")
				&& Method.Name.ends_with("Provider")
		})
		.collect()
}
