//! # Emit::RPC::Source::Vine_Module_Source: Renders Vine's `Configuration/Generated/Module.rs`
//!
//! ## Contract
//!
//! - Leaf `Source::Vine_Module_Source` of `Emit::RPC`; the parent router
//!   contract applies.

/// Renders Vine's `Configuration/Generated/Module.rs`.
pub fn Fn() -> String {

	let Header = Hosted::Markdown::Block::FenceBody::Fn(VINE_MODULE_HEADER);

	Hosted::Code::Pretty::Fn(
		quote! {
			/// Generated RPC handler rows for the `ExtHostRPC/*` surfaces.
			#[path = "RPC.rs"]
			pub mod RPC;
		},

		&Header,
	)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;

use crate::RPC::Header::Vine_Module_Header::Const as VINE_MODULE_HEADER;
