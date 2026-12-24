//! # Emit::RPC::Source::Mountain_Source_With: Renders Mountain's `Configuration/Generated/Water/RPC.rs` with shape methods
//!
//! ## Contract
//!
//! - Leaf `Source::Mountain_Source_With` of `Emit::RPC`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Record::Dispatch_Rows::Fn as Dispatch_Rows;
use crate::RPC::Token::Dispatch_Tokens::Fn as Dispatch_Tokens;
use crate::RPC::Record::Gap_Rows::Fn as Gap_Rows;
use crate::RPC::Token::Gap_Tokens::Fn as Gap_Tokens;
use crate::RPC::Header::Mountain_Header::Const as MOUNTAIN_HEADER;
use crate::RPC::Record::Method_Rows::Fn as Method_Rows;
use crate::RPC::Token::Method_Tokens::Fn as Method_Tokens;
use crate::RPC::Row::Struct as Row;
use crate::RPC::Token::Shape_Tokens::Fn as Shape_Tokens;

/// Renders Mountain's `Configuration/Generated/Water/RPC.rs` with shape
/// methods.
pub fn Fn(
	Rows:&[Row],

	Shape_Methods:&BBTreeMap<String, Vec<String>>,
) -> Result<String, String> {
	let Header = Hosted::Markdown::Block::FenceBody::Fn(MOUNTAIN_HEADER);

	let Shape = Shape_Tokens(Rows);

	let Methods = Method_Rows(Rows, Shape_Methods);

	let Dispatch = Dispatch_Rows(&Methods);

	let Gaps = Gap_Rows(Rows, Shape_Methods, &Dispatch);

	let Method_Table = Method_Tokens(&Methods);

	let Dispatch_Table = Dispatch_Tokens(&Dispatch);

	let Gap_Table = Gap_Tokens(&Gaps);

	Ok(Hosted::Code::Pretty::Fn(
		quote! {
			#Shape
			#Method_Table
			#Dispatch_Table
			#Gap_Table
		},
		&Header,
	))
}
