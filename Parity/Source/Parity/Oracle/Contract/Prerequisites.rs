//! # Parity::Parity::Oracle::Contract::Prerequisites: Prerequisites
//!
//! ## Contract
//!
//! - Leaf `Prerequisites` of `Parity::Parity::Oracle::Contract`; the parent
//!   router contract applies.

/// Prerequisites for a full-suite receipt.
pub(in crate::Parity::Comparison::Oracle) const Const:&[&str] = &[
	"Editor node_modules installed with pnpm (pnpm install)",

	"Editor compiled output (pnpm run compile)",

	"Electron unit-test harness downloaded (pnpm run electron)",

	"mocha and electron resolved from Editor node_modules",
];
