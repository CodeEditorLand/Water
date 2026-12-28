//! # Emit::RPC::Side_Of: Derives the side from a shape name prefix
//!
//! ## Contract
//!
//! - Leaf `Side_Of` of `Emit::RPC`; the parent router contract applies.

/// Derives the side from a shape name prefix.
pub fn Fn(Shape:&str) -> &'static str {

	if Shape.starts_with("MainThread") {
		"MainThread"
	} else if Shape.starts_with("ExtHost") || Shape.starts_with("IExtHost") {
		"ExtHost"
	} else {
		"Other"
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
