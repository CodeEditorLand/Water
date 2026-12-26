//! # Parity::Parity::Classify::Fn_For: per-surface classification with identity
//!
//! ## Contract
//!
//! - `Fn(Surface, Records) -> Enum`: classifies one observed surface with its
//!   canonical identity. `Node/*` rows are aggregate builtin runtime-boundary
//!   surfaces: different builtin methods legitimately return different result
//!   byte counts for the same argument count, and operational fs/network errors
//!   are environment dependent, not VS Code API parity mismatches. A `Node/*`
//!   surface with any recorded error classifies as `Expected`; otherwise
//!   `Match`.
//!
//! ## Limits
//!
//! - Non-`Node/*` surfaces delegate to `Classify::Fn`.

/// Classifies one observed surface with its canonical identity.
///
/// `Node/*` rows are aggregate builtin runtime-boundary surfaces: different
/// builtin methods legitimately return different result byte counts for the
/// same argument count, and operational fs/network errors are environment
/// dependent, not VS Code API parity mismatches. A `Node/*` surface with any
/// recorded error classifies as `Expected`; otherwise `Match`.
pub fn Fn(Surface:&str, Records:&[Struct]) -> Enum {

	if !Surface.starts_with("Node/") {
		return super::Fn(Records);
	}

	if Records.iter().any(|Record| Record.Error) {
		return Enum::Expected;
	}

	Enum::Match
}

use super::super::{Classification::Enum, Record::Struct};
