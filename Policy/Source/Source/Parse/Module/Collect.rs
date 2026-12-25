//! # Policy::Source::Parse::Module::Collect: AST fact collectors
//!
//! ## Contract
//!
//! - `Structure_Collector` collects imports, declarations, classes and
//!   namespaces.
//! - `Function_Collector` collects per-function call/taint/proxy facts.
//! - `Facts` holds expression facts used for return-dependence taint.
//! - `Facts_Collector` gathers calls and identifier references in one
//!   expression.
//! - `Command_Collector` collects command registrations in a workbench module.
//!
//! ## Limits
//!
//! - Collectors are pure AST visitors; refusals are owned by their callers.

pub(in crate::Source::Parse::Module) mod Structure_Collector;

pub(in crate::Source::Parse::Module) mod Function_Collector;

pub(in crate::Source::Parse::Module) mod Facts;

pub(in crate::Source::Parse::Module) mod Facts_Collector;

pub(in crate::Source::Parse::Module) mod Command_Collector;
