//! # Emit::RPC::Source::Source: Renders the generated `RPC.rs` for one Element under its header asset
//!
//! ## Contract
//!
//! - Leaf `Source::Source` of `Emit::RPC`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Row::Struct as Row;
use crate::RPC::Token::Shape_Tokens::Fn as Shape_Tokens;

/// Renders the generated `RPC.rs` for one Element under its header asset.
pub(crate) fn Fn(Rows:&[Row], Header_Asset:&str) -> Result<String, String> {
	let Header = Hosted::Markdown::Block::FenceBody::Fn(Header_Asset);

	Ok(Hosted::Code::Pretty::Fn(Shape_Tokens(Rows), &Header))
}
