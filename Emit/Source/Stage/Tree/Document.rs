//! # Emit::Tree::Document: Markdown tree contract table
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders the contract as a Markdown table.
//!
//! ## Limits
//!
//! - Pure string rendering of `Rows::Fn`.

/// Renders the contract as a Markdown table.
pub fn Fn() -> String {
	let mut Out = String::from(
		"| Element | Owner | Generated | Override | Features |\n| --- | --- | \
		 --- | --- | --- |\n",
	);

	for Row in super::Rows::Fn() {
		let Override = if Row.Override.is_empty() { "-" } else { Row.Override };

		let _ = write!(
			Out,
			"| {} | {} | `{}` | `{}` | `{}` |\n",
			Row.Element, Row.Owner, Row.Generated, Override, Row.Features
		);
	}

	Out
}

use std::fmt::Write as _;
