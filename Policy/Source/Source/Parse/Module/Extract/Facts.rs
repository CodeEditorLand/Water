//! # Policy::Source::Parse::Module::Extract::Facts: expression facts and name readers
//!
//! Router for the fact and name-reading children; each child owns its contract.

#[path = "Compute_Return_Used.rs"]
pub(in crate::Source::Parse::Module) mod Compute_Return_Used;

#[path = "Facts_Of_Expression.rs"]
pub(in crate::Source::Parse::Module) mod Facts_Of_Expression;

#[path = "Type_Query_Name.rs"]
pub(in crate::Source::Parse::Module) mod Type_Query_Name;

#[path = "Module_Export_Name.rs"]
pub(in crate::Source::Parse::Module) mod Module_Export_Name;

#[path = "Param_Name.rs"]
pub(in crate::Source::Parse::Module) mod Param_Name;
