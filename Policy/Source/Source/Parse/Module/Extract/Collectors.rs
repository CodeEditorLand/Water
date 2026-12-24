//! # Policy::Source::Parse::Module::Extract::Collectors: function-body and expression collectors
//!
//! Router for the collector children; each child owns its contract.

#[path = "Collect_Namespace_Object.rs"]
pub(in crate::Source::Parse::Module) mod Collect_Namespace_Object;

#[path = "Collect_Function_Body.rs"]
pub(in crate::Source::Parse::Module) mod Collect_Function_Body;

#[path = "Collect_Arrow_Function.rs"]
pub(in crate::Source::Parse::Module) mod Collect_Arrow_Function;

#[path = "Collect_Expression_Function.rs"]
pub(in crate::Source::Parse::Module) mod Collect_Expression_Function;
