//! # Parity::Parity::Classify: per-surface parity classification
//!
//! ## Contract
//!
//! - `Fn(Records) -> Enum`: classifies one observed surface from its recorded
//!   call rows - a real mismatch is any recorded error whose `Flow` is not an
//!   expected probe failure, or duplicate non-error call records sharing
//!   `ArgsBytes` but disagreeing on `ResultBytes`; a surface with no real
//!   mismatch but at least one expected failure is `Expected`, otherwise
//!   `Match`.
//!
//! ## Limits
//!
//! - Pure classification over already-validated rows; it does not verify row
//!   provenance or read files.

#[path = "Classify/Fn_For.rs"]
pub mod Fn_For;

/// Classifies one observed surface from its recorded call rows.
pub fn Fn(Records:&[Struct]) -> Enum {

	let mut By_Args:BBTreeMap<u64, BBTreeSet<u64>> = BBTreeMap::new();

	let mut Has_Expected = false;

	for Record in Records.iter() {
		if Record.Error {
			if Expected_Flow::Fn(&Record.Flow) {
				Has_Expected = true;
			} else {
				return Enum::Mismatch;
			}
		}

		if !Record.Error {
			By_Args
				.entry(Record.ArgsBytes)
				.or_default()
				.insert(Record.ResultBytes);
		}
	}

	if By_Args.values().any(|Item| Item.len() > 1) {
		return Enum::Mismatch;
	}

	if Has_Expected { Enum::Expected } else { Enum::Match }
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{Classification::Enum, Expected_Flow, Record::Struct};
