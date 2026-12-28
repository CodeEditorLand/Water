//! # Emit::RPC::Token::Shape_Tokens: Builds the shape `Handler` table tokens shared by Mountain and Vine
//!
//! ## Contract
//!
//! - Leaf `Token::Shape_Tokens` of `Emit::RPC`; the parent router contract
//!   applies.

/// Builds the shape `Handler` table tokens shared by Mountain and Vine.
pub(crate) fn Fn(Rows:&[Row]) -> TokenStream {

	let Digest = Digest(Rows);

	let Count = Rows.len();

	let Entries:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Surface, Shape, Side, Tile, Match, Provider, State) = (
				&Row.Surface,

				&Row.Shape,

				&Row.Side,

				&Row.Tile,

				&Row.Match,

				&Row.Provider,

				&Row.State,
			);

			quote! {
				Handler {
					Surface: #Surface,
					Shape: #Shape,
					Side: #Side,
					Tile: #Tile,
					Match: #Match,
					Provider: #Provider,
					State: #State,
				}
			}
		})
		.collect();

	quote! {
		/// One generated RPC handler row for an `ExtHostRPC/<Shape>` surface.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Handler {
			/// Exact surface name.
			pub Surface:&'static str,

			/// Shape segment after `ExtHostRPC/`.
			pub Shape:&'static str,

			/// Derived side (`MainThread`, `ExtHost` or `Other`).
			pub Side:&'static str,

			/// Tile id.
			pub Tile:&'static str,

			/// Match kind.
			pub Match:&'static str,

			/// Dispatch provider.
			pub Provider:&'static str,

			/// Row state (`Generated` or `Override`).
			pub State:&'static str,
		}

		/// Deterministic digest over the handler rows.
		pub const DIGEST:&str = #Digest;

		/// Number of generated RPC handler rows.
		pub const COUNT:usize = #Count;

		/// Generated RPC handler rows, sorted by `Surface`.
		pub const HANDLERS:&[Handler] = &[
			#(#Entries),*
		];

		/// Find the row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find(Surface:&str) -> Option<&'static Handler> {
			HANDLERS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Whether a row exists for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Known(Surface:&str) -> bool {
			HANDLERS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;

use crate::RPC::{Digest::Digest::Fn as Digest, Row::Struct as Row};
