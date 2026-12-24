//! # Emit::RPC::Token::Method_Tokens: Builds the method `Method` table tokens for Mountain
//!
//! ## Contract
//!
//! - Leaf `Token::Method_Tokens` of `Emit::RPC`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Digest::Digest::Fn as Digest;
use crate::RPC::Digest::Method_Digest::Fn as Method_Digest;
use crate::RPC::Record::Method_Row::Struct as Method_Row;
use crate::RPC::Row::Struct as Row;

/// Builds the method `Method` table tokens for Mountain.
pub(crate) fn Fn(Rows:&[Method_Row]) -> TokenStream {
	let Digest = Method_Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Method_Name, Side) =
				(&Row.Surface, &Row.Shape, &Row.Method, &Row.Side);

			quote! {
				Method {
					Surface: #Surface,
					Shape: #Shape,
					Method: #Method_Name,
					Side: #Side,
				}
			}
		})
		.collect();

	quote! {
		/// One generated RPC method row for an
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Method {
			/// Exact method surface name.
			pub Surface:&'static str,

			/// Shape segment after `ExtHostRPC/`.
			pub Shape:&'static str,

			/// Exact `$` method name.
			pub Method:&'static str,

			/// Derived side (`MainThread`, `ExtHost` or `Other`).
			pub Side:&'static str,
		}

		/// Deterministic digest over the method rows.
		pub const METHOD_DIGEST:&str = #Digest;

		/// Number of generated RPC method rows.
		pub const METHOD_COUNT:usize = #Count;

		/// Generated RPC method rows, sorted by `Surface`.
		pub const METHODS:&[Method] = &[
			#(#Entries),*
		];

		/// Find the row for an exact `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Method(Surface:&str) -> Option<&'static Method> {
			METHODS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Whether a row exists for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Method_Known(Surface:&str) -> bool {
			METHODS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}
