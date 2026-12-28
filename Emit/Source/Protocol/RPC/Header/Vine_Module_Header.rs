//! # Emit::RPC::Header::Vine_Module_Header: Documented header for Vine's generated `Module.rs`
//!
//! ## Contract
//!
//! - Leaf `Header::Vine_Module_Header` of `Emit::RPC`; the parent router
//!   contract applies.

/// Documented header for Vine's generated `Module.rs`.
pub(crate) const Const:&str = include_str!("../../../VineModule.md");

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
