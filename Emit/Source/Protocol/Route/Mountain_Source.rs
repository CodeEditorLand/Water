//! # Emit::Route::Mountain_Source: Renders Mountain's `Configuration/Generated/Water/Route.rs`
//!
//! ## Contract
//!
//! - Leaf `Mountain_Source` of `Emit::Route`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeSet;
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

use crate::Route::Digest::Fn as Digest;
use crate::Route::Row::Struct as Row;
use crate::Route::Selection::Struct as Selection;

/// Renders Mountain's `Configuration/Generated/Water/Route.rs`.
pub fn Fn(Selection:&Selection) -> String {
	let Row_Tokens:Vec<TokenStream> = Selection
		.Rows
		.iter()
		.map(|Row| {
			let ID = &Row.ID;

			let Kind = &Row.Kind;

			let Route = &Row.Route;

			let Shell = &Row.Shell;

			let Workbench = &Row.Workbench;

			let ExtensionHost = &Row.ExtensionHost;

			let Transport = &Row.Transport;

			let Compile = &Row.Compile;

			let Status = &Row.Status;

			let State = &Row.State;

			let Reason = &Row.Reason;

			let Evidence = &Row.Evidence;

			quote! {
				Row {
					ID: #ID,
					Kind: #Kind,
					Route: #Route,
					Shell: #Shell,
					Workbench: #Workbench,
					ExtensionHost: #ExtensionHost,
					Transport: #Transport,
					Compile: #Compile,
					Status: #Status,
					State: #State,
					Reason: #Reason,
					Evidence: #Evidence,
				}
			}
		})
		.collect();

	let Invariant_Tokens:Vec<TokenStream> = Selection
		.Invariants
		.iter()
		.map(|Invariant| quote! { #Invariant })
		.collect();

	let Count = Selection.Rows.len();

	let Total = Selection.Total;

	let Invalid = Selection.Invalid;

	let Digest = Digest(&Selection.Rows, &Selection.Invariants);

	Hosted::Code::Pretty::Fn(
		quote! {
			/// One generated route record row.
			#[allow(non_snake_case)]
			#[derive(Clone, Copy, Debug)]
			pub struct Row {
				/// Stable row identifier.
				pub ID:&'static str,

				/// Row kind (`Route`, `Combination`, `Profile` or `Overlay`).
				pub Kind:&'static str,

				/// Route/preset name.
				pub Route:&'static str,

				/// Shell dimension value.
				pub Shell:&'static str,

				/// Workbench dimension value.
				pub Workbench:&'static str,

				/// Extension-host dimension value.
				pub ExtensionHost:&'static str,

				/// Transport dimension value.
				pub Transport:&'static str,

				/// Compile flavours (comma separated).
				pub Compile:&'static str,

				/// Route status (`Valid`).
				pub Status:&'static str,

				/// Route state (`ProductTile` or `DriverCandidate`).
				pub State:&'static str,

				/// Reason or invariant evidence.
				pub Reason:&'static str,

				/// Evidence source.
				pub Evidence:&'static str,
			}

			/// The generated product route table, sorted by `ID`.
			pub const ROUTES:&[Row] = &[
				#(#Row_Tokens),*
			];

			/// Sorted unique invariant refusal reasons for invalid combinations.
			pub const INVARIANTS:&[&str] = &[
				#(#Invariant_Tokens),*
			];

			/// Number of product/valid route rows emitted.
			pub const COUNT:usize = #Count;

			/// Total route rows present in `RouteState.json`.
			pub const TOTAL_COUNT:usize = #Total;

			/// Number of invalid route rows present in `RouteState.json`.
			pub const INVALID_COUNT:usize = #Invalid;

			/// Deterministic digest of `ROUTES` and `INVARIANTS`.
			pub const DIGEST:&str = #Digest;

			/// Finds one generated route row by identifier.
			pub fn Find(ID:&str) -> Option<&'static Row> {
				ROUTES.iter().find(|Row| Row.ID == ID)
			}
		},
		"",
	)
}
