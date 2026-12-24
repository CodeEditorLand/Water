//! # Parity::Parity::UI::Scenarios: UI scenario plan loaders
//!
//! ## Contract
//!
//! - `Scenarios_Of::Fn(WaterDir, Events)`: loads generated scenarios from
//!   `UI.json`, `UIScenarios.json` or a package's `contributes`.
//! - `Scenarios_From_Package::Fn(Package)`: builds deterministic scenarios
//!   from `contributes.commands`, `menus` and `views`.
//! - `Slashed::Fn(Path)`: a path as portable serialized text.

#[path = "Scenarios/Scenarios_From_Package.rs"]
pub mod Scenarios_From_Package;

#[path = "Scenarios/Scenarios_Of.rs"]
pub mod Scenarios_Of;

#[path = "Scenarios/Slashed.rs"]
pub mod Slashed;
