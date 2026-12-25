//! # Parity::Parity::Oracle: bounded VS Code test-suite oracle receipt
//!
//! ## Contract
//!
//! - `Fn::Fn(<Editor>, <WaterDir>) -> Result<Value, String>`: scans
//!   `<Editor>/src/vs/workbench/api/test/**` for VS Code test scenario metadata
//!   and corroboration rows in one parse per file (`Policy::Tests::Both::Fn`),
//!   digests every test source file, reads the optional
//!   `<WaterDir>/diagnostics.json` summary
//!   (`Typecheck::Typecheck::Summary::Fn`) and the optional
//!   `<WaterDir>/OracleExecution.json` bounded-run summary, then writes the
//!   deterministic document to `<WaterDir>/Oracle.json` and
//!   `<WaterDir>/receipts/Oracle.json`.
//! - `MUST` report `counts`, `sources`, `scenarios`, `corroboration`,
//!   `diagnostics`, `execution`, `policy`, `digests` (diagnostics, events,
//!   execution, parity and policy when present) and an explicit `gap`; the gap
//!   stays `feasible:false` until a bounded execution receipt is present, then
//!   records the executed counts/status and keeps the full-suite limitation.
//! - `MUST` encode the bounded Oracle policy in `policy`: the supported
//!   evidence is the bounded common mocha subset (`OracleExecution.json`), and
//!   the full VS Code suite requires the Editor install harness (documented
//!   command, prerequisites and acceptance criteria). A supplied receipt may
//!   claim `gap.fullSuite:true` only when its status is `full`, its executed
//!   files/suites/tests cover every parsed source/suite/test and `failed` is 0.
//! - `MUST` stay deterministic: sorted lists, relative paths and no timestamps.
//! - Refuses a missing Editor directory (`Editor_Missing`), unreadable or
//!   unparsable test files (via `Policy`), a malformed `diagnostics.json` (via
//!   `Typecheck::Typecheck::Summary::Fn`), a malformed `OracleExecution.json`
//!   and unwritable outputs (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Metadata-only unless `OracleExecution.json` is supplied; the oracle never
//!   invokes Node, mocha or electron itself and the full VS Code test suite
//!   remains open until the Editor harness prerequisites are met.
//! - Diagnostics are read from `<WaterDir>/diagnostics.json`; the oracle does
//!   not invoke the type checker.
//! - Only `src/vs/workbench/api/test/**` is scanned; the bounded supported
//!   subset is the `common/**` mocha files.

#[path = "Oracle/Contract.rs"]
pub mod Contract;

#[path = "Oracle/Execution.rs"]
pub mod Execution;

#[path = "Oracle/Fn.rs"]
pub mod Fn;

#[path = "Oracle/Policy.rs"]
pub mod Policy;
