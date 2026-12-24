//! # Policy::Contract: policy data types, rules and matcher contracts
//!
//! ## Contract
//!
//! - `Key_Name` reads an exact static property key name.
//! - `Match` matches a host method against ordered rule matchers.
//! - `Model` declares the policy types, graph model and evidence output.
//! - `Rules` holds channel classification rules as data.
//!
//! ## Limits
//!
//! - Schema index: declaration file; each child owns its contract and refusals.

pub mod Key_Name;

pub mod Match;

pub mod Model;

pub mod Rules;
