//! # Core::Surface::Dictionary: dictionary surfaces and aliases
//!
//! ## Contract
//!
//! - `Dictionary::Fn(Value)`: dictionary surfaces from `Dictionary.json` JSON
//!   (`surfaces` array), deduplicated, sorted, non-empty; validation errors
//!   are discarded and yield an empty set.
//! - `Dictionary_Checked::Fn(Value)`: validated dictionary surfaces with
//!   canonical error text: a missing `surfaces` array or a non-string entry
//!   refuses.
//! - `Aliases::Fn(Model, Dictionary)`: dictionary surfaces that alias a schema
//!   callable method (a dictionary surface with a `/` whose final
//!   `/`-separated segment names a schema callable method is the same surface
//!   as that method).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Aliases;

pub mod Dictionary;

pub mod Dictionary_Checked;
