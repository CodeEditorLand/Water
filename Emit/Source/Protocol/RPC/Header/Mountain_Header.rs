//! # Emit::RPC::Header::Mountain_Header: Documented header for Mountain's generated `RPC.rs`
//!
//! ## Contract
//!
//! - Leaf `Header::Mountain_Header` of `Emit::RPC`; the parent router contract
//!   applies.

/// Documented header for Mountain's generated `RPC.rs`.
pub(crate) const Const:&str = include_str!("../../../RPC.md");

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
