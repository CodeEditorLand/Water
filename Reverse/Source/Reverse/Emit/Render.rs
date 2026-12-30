//! # Reverse::Reverse::Emit::Render: Render
//!
//! ## Contract
//!
//! - Leaf `Render` of `Reverse::Reverse::Emit`; the parent router contract
//!   applies.

/// Parses generated tokens with `syn` and formats them with `prettyplease`
/// under a header comment.
pub(in crate::Reverse) fn Fn(
	Tokens:TokenStream,

	Header:&str,
) -> Result<String, String> {

	let File = syn::parse2::<syn::File>(Tokens).map_err(|Error| {
		format!("Reverse refused: generated source is not valid Rust: {Error}")
	})?;

	let Body = prettyplease::unparse(&File);

	Ok(format!("{Header}\n\n{Body}"))
}

use proc_macro2::TokenStream;
