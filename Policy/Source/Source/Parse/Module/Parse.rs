//! # Policy::Source::Parse::Module::Parse: module and command parsers
//!
//! ## Contract
//!
//! - `Parse(<Text>, <Relative_Path>) -> Result<Module, String>`: parses one
//!   module and collects its structure facts.
//! - `Parse_Commands(<Text>, <Relative_Path>) ->
//!   Result<(Vec<Command_Registration>, Module), String>`: parses the module
//!   and collects command registrations.
//! - `Parse_Protocol(<Text>, <Relative_Path>) -> Result<(Module, Protocol),
//!   String>`: parses a protocol module once, collecting structure facts and
//!   protocol channels from the same AST.
//! - `Parse_Module_Program` collects module structure facts from an already
//!   parsed program.
//!
//! ## Limits
//!
//! - Refusals are owned by each parser (`Result` naming the path and
//!   diagnostics).

pub mod Parse;

pub mod Parse_Commands;

pub mod Parse_Protocol;

pub(in crate::Source::Parse::Module) mod Parse_Module_Program;
