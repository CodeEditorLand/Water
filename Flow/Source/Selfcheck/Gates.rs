//! # Flow::Selfcheck::Gates: naming and fixture gates
//!
//! ## Contract
//!
//! - `Naming` gates every emitted identifier against the schema symbols or
//!   dictionary surfaces and every exact map row against a declared surface.
//! - `Fixture_Round_Trip` regenerates the TypeScript fixtures from `Schema.json`
//!   and proves they reparse to the same interfaces and methods.
//! - `Fixture_Determinism` generates the TypeScript fixture texts twice and
//!   compares their bytes.
//!
//! ## Limits
//!
//! - `Naming` requires the Reverse stub directory and treats `Generated/Water`
//!   as optional.
//! - Fixture checks compare interfaces and methods only.

pub(in crate::Selfcheck) mod Naming;

pub(in crate::Selfcheck) mod Fixture_Round_Trip;

pub(in crate::Selfcheck) mod Fixture_Determinism;
