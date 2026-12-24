//! # Emit::RPC::Record::Dispatch_Rows: Filters method rows to `MainThread*Shape` dispatch rows
//!
//! ## Contract
//!
//! - Leaf `Record::Dispatch_Rows` of `Emit::RPC`; the parent router contract applies.

/// Filters method rows to `MainThread*Shape` dispatch rows.
pub(crate) fn Fn(Methods:&[Method_Row]) -> Vec<Dispatch_Row> {
	Methods
		.iter()
		.filter(|Row| Row.Shape.starts_with("MainThread"))
		.map(|Row| {
			Dispatch_Row {
				Surface:Row.Surface.clone(),
				Shape:Row.Shape.clone(),
				Method:Row.Method.clone(),
			}
		})
		.collect()
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Record::Dispatch_Row::Struct as Dispatch_Row;
use crate::RPC::Record::Method_Row::Struct as Method_Row;
use crate::RPC::Row::Struct as Row;
