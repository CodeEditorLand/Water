//! # LibraryExtension::Build::Policy::Read: optional-string, parse, path and read leaves
//!
//! ## Contract
//!
//! - Declares the `Read` children of `Policy`: `Optional_String`,
//!   `Parse_Policy`, `Policy_Path` and `Read_Policy`; each is read from
//!   `Policy/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Optional_String.rs"]
pub mod Optional_String;

#[path = "Parse_Policy.rs"]
pub mod Parse_Policy;

#[path = "Policy_Path.rs"]
pub mod Policy_Path;

#[path = "Read_Policy.rs"]
pub mod Read_Policy;
