//! # Harness::Harness::Process::Child::Guard: Guard
//!
//! ## Contract
//!
//! - Leaf `Guard` of `Harness::Harness::Process::Child`; the parent router
//!   contract applies.

/// Owns one spawned server child.
pub struct Struct {

	pub(in crate::Harness::Process::Child) Inner:Option<std::process::Child>,
}

pub mod ID;

pub mod ImplDrop;

pub mod New;

pub mod Stop;

pub mod Try_Wait;
