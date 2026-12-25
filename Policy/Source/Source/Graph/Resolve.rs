//! # Policy::Source::Graph::Resolve: resolve call facts into edges and pseudo hosts
//!
//! ## Contract
//!
//! - `Resolve_Call` resolves one call fact in the context of its function and
//!   module.
//! - `Resolve_Host` adds a host edge, validating channel + method against the
//!   protocol.
//! - `Resolve_Class_Member` resolves a member call on a class instance.
//! - `Resolve_Type_Member` resolves a member call on a type name.
//! - `Resolve_Var_Type` resolves a variable initializer to a class instance or
//!   service interface.
//! - `Resolve_Class` resolves a class/interface name to a class declaration.
//! - `Resolve_Function` resolves a function name to a top-level function
//!   declaration.
//! - `Resolve_Import_Path` resolves a relative TypeScript import to a module
//!   path key.
//!
//! ## Limits
//!
//! - Resolution depth for classes, functions and variable initializers is
//!   capped at 8.

pub(in crate::Source::Graph) mod Resolve_Call;

pub(in crate::Source::Graph) mod Resolve_Class;

pub(in crate::Source::Graph) mod Resolve_Class_Member;

pub(in crate::Source::Graph) mod Resolve_Function;

pub mod Resolve_Import_Path;

pub(in crate::Source::Graph) mod Resolve_Host;

pub(in crate::Source::Graph) mod Resolve_Type_Member;

pub(in crate::Source::Graph) mod Resolve_Var_Type;
