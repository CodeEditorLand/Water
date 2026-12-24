//! # Environment::Library: the ephemeral environment crate root
//!
//! ## Contract
//!
//! - Declares `Environment`; the host helpers stay in `Hosted` and the
//!   entry point is `Environment::Environment::Fn`.
//! - `MUST` build as a standalone crate: `Environment::Environment::Fn` clears an out
//!   directory, writes a minimal `package.json`, installs with pnpm, and
//!   records `Manifest.json` (roles, roots, installed count) plus
//!   `tsconfig.json` and `Stubs.d.ts` for `development`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Environment` owns the refusals
//!   (`Role_Unknown`, `Package_Missing`, `Install_Failed`).
//! - Water's Configuration crate root re-exports `Environment::Environment`.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

pub mod Environment;
