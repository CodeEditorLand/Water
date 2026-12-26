//! # LibraryExtension::Build::API::API_Value: API
//!
//! ## Contract
//!
//! - Leaf `API_Value` of `LibraryExtension::Build::API`; the parent router
//!   contract applies.

/// Renders the generated `API.json` value: the first-overload parameter map
/// from `Schema.json`'s `api` section, keyed `Namespace.Name`.
pub fn Fn(Model:&Schema::Schema::Shape::Model::Struct) -> serde_json::Value {

	serde_json::to_value(Schema::Schema::Operation::API_Params::Fn(Model))
		.unwrap_or_else(|_| serde_json::json!({}))
}
