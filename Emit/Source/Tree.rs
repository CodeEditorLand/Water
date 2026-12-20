//! # Emit::Tree: per-Element Generated/Override tree contract
//!
//! ## Contract
//!
//! - `Contract`: one row per Element tree owned by Water (`Element`, `Owner`,
//!   `Generated`, `Override`, `Features`).
//! - `Rows() -> &'static [Contract]`: the declared tree contracts sorted by
//!   `Element`.
//! - `For(<Element>) -> Option<&'static Contract>`: lookup by Element name.
//! - `Document() -> String`: renders the contract as a Markdown table for
//!   documentation.
//! - `MUST` name the owner, the Element-relative Generated/Override paths and
//!   the Cargo feature names that compile each tree; a tree with no override
//!   tree records an empty `Override`.
//! - Refuses nothing: pure data and string rendering (mechanism: `Option` for
//!   an unknown Element).
//!
//! ## Limits
//!
//! - Does not read `Cargo.toml` or `Library.rs`; tests and reviewers keep the
//!   declared rows aligned with the Element features they name.
//! - Lists only Elements Water writes into; other Elements own their own
//!   generated trees.

/// One Element's Generated/Override tree contract.
pub struct Contract {
	/// Element name.
	pub Element:&'static str,

	/// Generator that owns the tree.
	pub Owner:&'static str,

	/// Element-relative generated tree root.
	pub Generated:&'static str,

	/// Element-relative authored override tree root, empty when absent.
	pub Override:&'static str,

	/// Cargo features that compile the trees.
	pub Features:&'static str,
}

/// The declared per-Element tree contracts, sorted by `Element`.
pub fn Rows() -> &'static [Contract] {
	&[
		Contract {
			Element:"Mountain",
			Owner:"Water Emit",
			Generated:"Configuration/Generated",
			Override:"Configuration/Override",
			Features:"Water_Generated, Water_Override",
		},
		Contract {
			Element:"Vine",
			Owner:"Water Emit",
			Generated:"Configuration/Generated",
			Override:"",
			Features:"Water_Generated",
		},
	]
}

/// Looks up one Element's tree contract by name.
pub fn For(Element:&str) -> Option<&'static Contract> {
	Rows().iter().find(|Row| Row.Element == Element)
}

/// Renders the contract as a Markdown table.
pub fn Document() -> String {
	let mut Out = String::from(
		"| Element | Owner | Generated | Override | Features |\n| --- | --- | \
		 --- | --- | --- |\n",
	);

	for Row in Rows() {
		let Override = if Row.Override.is_empty() {
			"-"
		} else {
			Row.Override
		};

		Out.push_str(&format!(
			"| {} | {} | `{}` | `{}` | `{}` |\n",
			Row.Element, Row.Owner, Row.Generated, Override, Row.Features
		));
	}

	Out
}
