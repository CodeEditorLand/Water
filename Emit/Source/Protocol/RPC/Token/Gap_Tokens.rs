//! # Emit::RPC::Token::Gap_Tokens: Builds the explicit `MainThread*Shape` gap table tokens for Mountain
//!
//! ## Contract
//!
//! - Leaf `Token::Gap_Tokens` of `Emit::RPC`; the parent router contract applies.

/// Builds the explicit `MainThread*Shape` gap table tokens for Mountain.
pub(crate) fn Fn(Rows:&[Gap_Row]) -> TokenStream {
	let Digest = Gap_Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Reason) =
				(&Row.Surface, &Row.Shape, &Row.Reason);

			quote! {
				Gap {
					Surface: #Surface,
					Shape: #Shape,
					Reason: #Reason,
				}
			}
		})
		.collect();

	quote! {
		/// One generated `MainThread*Shape` gap row for a resolved shape with
		/// no dispatch rows.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Gap {
			/// Exact shape surface name.
			pub Surface:&'static str,

			/// `MainThread*Shape` interface name.
			pub Shape:&'static str,

			/// Explicit gap reason (`EmptyShapeMethods`,
			/// `MissingShapeMethods` or `NoDispatchRows`).
			pub Reason:&'static str,
		}

		/// Deterministic digest over the gap rows.
		pub const GAP_DIGEST:&str = #Digest;

		/// Number of generated `MainThread*Shape` gap rows.
		pub const GAP_COUNT:usize = #Count;

		/// Generated `MainThread*Shape` gap rows, sorted by `Surface`.
		pub const GAPS:&[Gap] = &[
			#(#Entries),*
		];

		/// Find the gap row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find_Gap(Surface:&str) -> Option<&'static Gap> {
			GAPS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Find the gap row for a `MainThread*Shape` interface name.
		pub fn Gap_Shape(Shape:&str) -> Option<&'static Gap> {
			GAPS.iter().find(|Each| Each.Shape == Shape)
		}

		/// Whether a gap row exists for an exact `ExtHostRPC/<Shape>`
		/// surface.
		pub fn Gap_Known(Surface:&str) -> bool {
			GAPS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Digest::Digest::Fn as Digest;
use crate::RPC::Digest::Gap_Digest::Fn as Gap_Digest;
use crate::RPC::Record::Gap_Row::Struct as Gap_Row;
use crate::RPC::Row::Struct as Row;
