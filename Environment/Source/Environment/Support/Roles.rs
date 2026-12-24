//! # Environment::Environment::Support::Roles: supported environment roles
//!
//! ## Contract
//!
//! - `Const: [&str; 3]` lists the supported roles: `production`,
//!   `development` and `extension`.
//!
//! ## Limits
//!
//! - A fixed literal list; it does not discover roles.

/// Roles an environment can be provisioned for.
pub const Const:[&str; 3] = ["production", "development", "extension"];
