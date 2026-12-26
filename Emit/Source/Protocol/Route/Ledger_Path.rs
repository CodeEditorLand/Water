//! # Emit::Route::Ledger_Path: Resolves the R2P2 ledger path: `<WaterDir>/RouteState.json`, else `<WaterDir>/Target/RouteState.json`
//!
//! ## Contract
//!
//! - Leaf `Ledger_Path` of `Emit::Route`; the parent router contract applies.

/// Resolves the R2P2 ledger path: `<WaterDir>/RouteState.json`, else
/// `<WaterDir>/Target/RouteState.json`.
pub(crate) fn Fn(WaterDir:&Path) -> Option<PathBuf> {

	let Direct = WaterDir.join("RouteState.json");

	if Direct.is_file() {
		return Some(Direct);
	}

	let Target = WaterDir.join("Target").join("RouteState.json");

	if Target.is_file() { Some(Target) } else { None }
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use proc_macro2::TokenStream;

use quote::quote;

use serde_json::Value;
