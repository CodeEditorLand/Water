//! # Coverage::Library: the coverage ledger crate root
//!
//! ## Contract
//!
//! - Declares the `Coverage` module; the canonical port mapping lives at
//!   `Coverage::Coverage::Port::{Canonical_Port, Canonical_Port_By_Method,
//!   Shape_Of_Method, Proxy_Order_Of}::Fn` so
//!   `Parity::Parity::Fn::Normalize_Event_Port::Fn` normalizes observed gRPC
//!   ports to the same `ExtHostRPC/<Shape>` surfaces as coverage.
//! - `MUST` build as a standalone crate: `Coverage::Coverage::Fn` reads `Schema.json` (or
//!   parses the Editor via `Schema`) union `Dictionary.json`,
//!   `Map/Mountain.json`, `Generated/Water/**`, optional observed events
//!   (`Harness/Events.json` else `Events.json`) or tile receipts
//!   (`Tile/**/*.json`), optional `Unobservable.json` classification rows
//!   (`{Surface, Witness}`), `Policy.json` `surfaces[].Surface` coverage and
//!   writes `<WaterDir>/Coverage.json` with the legacy ledger and the route
//!   partition; `Coverage::Coverage::Gate::Check::Fn` gates the route partition (`gap == 0`,
//!   `policyMissing == 0`, `unmatched == 0`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Coverage` owns the refusals
//!   (missing schema source, missing dictionary/map, malformed JSON).
//! - It is a standalone crate dependency; Water's Configuration binary calls it
//!   as `Coverage::Coverage::Fn` and `Coverage::Coverage::Gate::Check::Fn`.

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

pub mod Coverage;
