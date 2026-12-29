//! # CLI::Freeze: refuse frozen Water generation verbs before dispatch
//!
//! ## Contract
//!
//! - `Check(Verb: &Enum) -> Result<(), String>`: the single generation-freeze
//!   policy for the Water CLI. It refuses `Emit` unless `--Check` is set, and
//!   refuses `Flow` and `Harness`, before any generator, probe or ledger write
//!   runs; the error names the replacement owner (`Maintain`).
//! - `Emit --Check` stays allowed: it emits into a temporary tree and compares
//!   it with the committed trees, so it is the read-only `WaterEmitCheck` gate
//!   kept until Maintain owns the generated trees.
//! - `MUST NOT` freeze any other verb: ledger builders, probes and `Selfcheck`
//!   stay reachable for the kept gates and research until their retirement.
//!
//! ## Limits
//!
//! - Guards the CLI generation entrypoint only; the library leaves
//!   (`Emit::Emit::Fn`, `Flow::Flow::Entry::*`, `Harness::Harness::Fn`) remain
//!   intact for the kept gates and their unit tests until the pipeline is
//!   deleted.
//! - Because: the CLI is the one generation command surface Maintain and
//!   operators invoke; refusing before dispatch keeps `Element/Water/Target`
//!   ledgers and the committed generated trees read-only during the migration.
pub fn Check(Verb:&Enum) -> Result<(), String> {
	match Verb {
		Enum::Emit { Check:true, .. } => Ok(()),

		Enum::Emit { .. } => Err(
			"Water generation is frozen: `Water Emit` is disabled; Maintain \
			 owns generation. `Water Emit --Check` stays read-only for the \
			 WaterEmitCheck gate."
			.to_string(),
		),

		Enum::Flow { .. } => Err(
			"Water generation is frozen: `Water Flow` is disabled; Maintain \
			 owns generation and `Element/Water/Target` ledgers are read-only."
			.to_string(),
		),

		Enum::Harness { .. } => Err(
			"Water probe generation is frozen: `Water Harness` is disabled; \
			 Maintain owns generation and `Element/Water/Target` ledgers are \
			 read-only."
			.to_string(),
		),

		_ => Ok(()),
	}
}

use crate::CLI::Verb::Enum;
