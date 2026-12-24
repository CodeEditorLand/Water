//! # Environment::Environment::Support: private helper router
//!
//! ## Contract
//!
//! - Declares the private helpers `Pnpm_Program`, `Roles`, `Root_Present`,
//!   `Simplify`, `Stubs` and `Up_To_Date` used by `Environment::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod Pnpm_Program;

pub(super) mod Roles;

pub(super) mod Root_Present;

pub(super) mod Simplify;

pub(super) mod Stubs;

pub(super) mod Up_To_Date;
