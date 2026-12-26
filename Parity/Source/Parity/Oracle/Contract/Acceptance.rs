//! # Parity::Parity::Oracle::Contract::Acceptance: Acceptance
//!
//! ## Contract
//!
//! - Leaf `Acceptance` of `Parity::Parity::Oracle::Contract`; the parent router
//!   contract applies.

/// Acceptance criteria before a supplied receipt may claim the full suite.
pub(in crate::Parity::Comparison::Oracle) const Const:&[&str] = &[
	"OracleExecution.json status is full",

	"executed files, suites and tests equal Oracle.json counts files, suites and tests",

	"failed is 0 and passed + failed + skipped equals tests",

	"Oracle.json gap.fullSuite is true and gap.bounded is false",

	"Oracle.json and receipts/Oracle.json are byte-identical and Oracle tests plus Selfcheck pass",
];
