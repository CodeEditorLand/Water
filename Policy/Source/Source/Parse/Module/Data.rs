//! # Policy::Source::Parse::Module::Data: parsed module fact types
//!
//! ## Contract
//!
//! - `Import` is one import binding.
//! - `Var_Init` is a variable initializer shape.
//! - `Call` is one call expression fact inside a function body.
//! - `Function` is one parsed function/helper/method/API surface body.
//! - `Class` is one parsed class.
//! - `Module` is one parsed module.
//! - `Command_Registration` is one command registration.
//! - `Command_Handler` is the handler form of a command registration.
//!
//! ## Limits
//!
//! - Schema index: declaration file; each child owns its contract.

pub mod Import;

pub mod Var_Init;

pub mod Call;

pub mod Function;

pub mod Class;

pub mod Module;

pub mod Command_Registration;

pub mod Command_Handler;
