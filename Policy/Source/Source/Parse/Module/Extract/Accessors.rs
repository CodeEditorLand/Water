//! # Policy::Source::Parse::Module::Extract::Accessors: service accessor extraction
//!
//! Router for the service accessor helpers; each child owns its contract.

#[path = "Service_Accessor_Interface.rs"]
pub(in crate::Source::Parse::Module) mod Service_Accessor_Interface;

#[path = "Service_Accessor_Target.rs"]
pub mod Service_Accessor_Target;
