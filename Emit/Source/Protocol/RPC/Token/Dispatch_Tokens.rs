//! # Emit::RPC::Token::Dispatch_Tokens: Builds the `MainThread*Shape` dispatch table tokens for Mountain
//!
//! ## Contract
//!
//! - Leaf `Token::Dispatch_Tokens` of `Emit::RPC`; the parent router contract applies.

/// Builds the `MainThread*Shape` dispatch table tokens for Mountain.
pub(crate) fn Fn(Rows:&[Dispatch_Row]) -> TokenStream {
	let Digest = Dispatch_Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Method_Name) =
				(&Row.Surface, &Row.Shape, &Row.Method);

			quote! {
				Dispatch {
					Surface: #Surface,
					Shape: #Shape,
					Method: #Method_Name,
				}
			}
		})
		.collect();

	quote! {
		/// One generated `MainThread*Shape` dispatch row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Dispatch {
			/// Exact method surface name.
			pub Surface:&'static str,

			/// `MainThread*Shape` interface name.
			pub Shape:&'static str,

			/// Exact `$` method name.
			pub Method:&'static str,
		}

		/// Deterministic digest over the dispatch rows.
		pub const DISPATCH_DIGEST:&str = #Digest;

		/// Number of generated `MainThread*Shape` dispatch rows.
		pub const DISPATCH_COUNT:usize = #Count;

		/// Generated `MainThread*Shape` dispatch rows, sorted by `Surface`.
		pub const DISPATCH:&[Dispatch] = &[
			#(#Entries),*
		];

		/// Find the dispatch row for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Dispatch(Surface:&str) -> Option<&'static Dispatch> {
			DISPATCH.iter().find(|Each| Each.Surface == Surface)
		}

		/// Find the dispatch row for a `MainThread*Shape` method pair.
		pub fn Dispatch_Method(
			Shape:&str,

			Method:&str,
		) -> Option<&'static Dispatch> {
			DISPATCH
				.iter()
				.find(|Each| Each.Shape == Shape && Each.Method == Method)
		}
	}
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Digest::Digest::Fn as Digest;
use crate::RPC::Digest::Dispatch_Digest::Fn as Dispatch_Digest;
use crate::RPC::Record::Dispatch_Row::Struct as Dispatch_Row;
use crate::RPC::Row::Struct as Row;
