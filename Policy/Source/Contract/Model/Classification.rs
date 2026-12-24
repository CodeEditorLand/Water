//! # Policy::Contract::Model::Classification: effect, strategy and rule shapes
//!
//! ## Contract
//!
//! - `Effect` orders capability from `Pure` through `External`.
//! - `Strategy` selects harness handling: `Fuzz`, `Mock`, `Sandbox`, `Skip`.
//! - `Matcher` is one signature/channel matcher inside a `Rule`.
//! - `Rule` is a classification rule as data.
//!
//! ## Limits
//!
//! - Schema index: declaration file; each child owns its contract.

pub mod Effect;

pub mod Strategy;

pub mod Matcher;

pub mod Rule;
