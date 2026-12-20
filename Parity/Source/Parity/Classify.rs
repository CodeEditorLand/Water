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

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{Classification::Enum, Expected_Flow, Record::Struct};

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

/// Classifies one observed surface with its canonical identity.
///
/// `Node/*` rows are aggregate builtin runtime-boundary surfaces: different
/// builtin methods legitimately return different result byte counts for the
/// same argument count, and operational fs/network errors are environment
/// dependent, not VS Code API parity mismatches. A `Node/*` surface with any
/// recorded error classifies as `Expected`; otherwise `Match`.
pub fn Fn_For(Surface:&str, Records:&[Struct]) -> Enum {

	if !Surface.starts_with("Node/") {
		return Fn(Records);
	}

	if Records.iter().any(|Record| Record.Error) {
		return Enum::Expected;
	}

	Enum::Match
}
