//! # Emit::Cocoon::Protocol: Protocol category
//!
//! ## Contract
//!
//! - Declares `Parse_JSON`, `Read_JSON`, `Read_Observed`, `Read_Policy`,
//!   `Read_Protocol`, `Resolve_Shape`, `Text_Field`; each child owns its
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Parse_JSON;

pub mod Read_JSON;

pub mod Read_Observed;

pub mod Read_Policy;

pub mod Read_Protocol;

pub mod Resolve_Shape;

pub mod Text_Field;
