//! # Policy::Source::Graph::Support: resolution facts and predicates
//!
//! ## Contract
//!
//! - `Resolved` is the call edge, unresolved facts and pseudo host produced by
//!   one call.
//! - `Proxy_Key` finds a lexical proxy context key for a receiver name/field.
//! - `Resolved_Type` is a resolved receiver type.
//! - `Init_Is_Type` returns whether an initializer is an explicit type
//!   annotation.
//! - `Is_Builtin` recognizes JavaScript/TypeScript globals and runtime helpers.
//!
//! ## Limits
//!
//! - Builtin matching is a fixed literal list.

pub(in crate::Source::Graph) mod Init_Is_Type;

pub(in crate::Source::Graph) mod Is_Builtin;

pub(in crate::Source::Graph) mod Proxy_Key;

pub(in crate::Source::Graph) mod Resolved;

pub(in crate::Source::Graph) mod Resolved_Type;
