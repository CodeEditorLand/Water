//! # Harness::Harness::Output::Probe: resolve the probe addon path
//!
//! ## Contract
//!
//! - `Path::Fn(WaterDir) -> Result<String, String>`: resolves using
//!   `WATER_PROBE_PATH` as the explicit value and `Home::Probe::Fn()` as the
//!   fallback.
//! - `Candidates::Fn(WaterDir) -> Vec<PathBuf>`: `<WaterDir>/probe.node`,
//!   `<WaterDir>/debug/probe.node`, then `Home::Probe::Fn()`.
//! - `Resolve::Fn(WaterDir, Given) -> Result<String, String>`: pure resolution
//!   with `Home::Probe::Fn()` as the fallback.
//! - `Resolve_With::Fn(WaterDir, Given, Fallback) -> Result<String, String>`:
//!   pure resolution with an explicit fallback path.
//! - `MUST` return a non-empty trimmed `Given` verbatim without checking that
//!   it exists, except that an existing file is canonicalized to an absolute
//!   path.
//! - Every resolved existing candidate MUST be canonicalized to an absolute
//!   path so a relative `WaterDir` cannot produce a path Node resolves against
//!   its own working directory.
//! - Refuses when no candidate is a file (`Probe_Missing`, mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify that the resolved addon is a loadable native module.

pub mod Candidates;

pub mod Canonical;

pub mod Path;

pub mod Resolve;

pub mod Resolve_With;
