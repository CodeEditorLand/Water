//! # Emit::RPC::Header::Vine_Header: Documented header for Vine's generated `RPC.rs`
//!
//! ## Contract
//!
//! - Leaf `Header::Vine_Header` of `Emit::RPC`; the parent router contract
//!   applies.

/// Documented header for Vine's generated `RPC.rs`.
pub(crate) const Const:&str = include_str!("../../../Vine.md");

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
