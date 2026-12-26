//! # VSCode::Parse::Protocol_Table: declared protocol fact table
//!
//! ## Contract
//!
//! - `Struct`: the declared protocol table Rest writes beside
//!   `vscode-schema.json`, carrying `Inventory: Inventory::Protocol::Struct`.
//!
//! ## Limits
//!
//! - Deserialization-only view; does not validate counts or shapes.

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Struct {

	/// Inventory counts and shape method/signature lists.
	pub(super) Inventory:Schema::Schema::Inventory::Protocol::Struct,
}
