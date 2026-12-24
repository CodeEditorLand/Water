//! # Parity::Parity::UI: generated UI scenario and event receipt
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir) -> Result<Value, String>`: reads the recorded `ui/ok`
//!   and `ui/fail` event rows and the generated UI scenario plan, and writes
//!   `<WaterDir>/receipts/UI.json`.
//! - `Generate::Fn(Repo, WaterDir) -> Result<Value, String>`: walks
//!   `<Repo>/extensions/*/package.json` contribution manifests, derives one
//!   scenario per unique `command`/`menu`/`view` id, sorts by `ID`, dedupes by
//!   `ID`, and writes `<WaterDir>/UI.json` as `{counts, scenarios, source}`;
//!   `counts` reports unique `commands`, `menus`, `views` and `scenarios`.
//! - `MUST` derive the scenario plan from the generated `<WaterDir>/UI.json`
//!   first, then a `UIScenarios.json` or `package.json` fallback (`commands`,
//!   `menus` and `views`): `UI.json`, `UIScenarios.json`,
//!   `Harness/Extension/UIScenarios.json`, `Harness/UIScenarios.json`, then
//!   `<WaterDir>/package.json`, `Harness/Extension/package.json`,
//!   `Harness/package.json`, or the recorded run's
//!   `serverRoot/extensions/water-probe/package.json` in that order.
//! - `MUST` report observed UI steps, surfaces, flows, PIDs and failure details
//!   sorted and unique, plus the generated scenario coverage (observed, missing
//!   and extra steps).
//! - `MUST` stay deterministic: no timestamps and sorted lists.
//! - `MUST` serialise `source` with forward slashes so the same tree yields the
//!   same `UI.json` and receipt bytes on every host.
//! - Refuses a malformed events, scenario or package file (mechanism: `Result`
//!   naming the path).
//!
//! ## Limits
//!
//! - Reads recorded evidence; it does not execute the workbench.
//! - A scenario whose step was not recorded in `ui/*` is reported as missing,
//!   not failed.

#[path = "UI/Fn.rs"]
pub mod Fn;

#[path = "UI/Generate.rs"]
pub mod Generate;

#[path = "UI/Scenarios.rs"]
pub mod Scenarios;
