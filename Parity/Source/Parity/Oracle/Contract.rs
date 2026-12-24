//! # Parity::Parity::Oracle::Contract: oracle receipt names and policy constants
//!
//! ## Contract
//!
//! - `Receipt::Const`: receipt path relative to `WaterDir`.
//! - `Cases::Const`: maximum execution case rows copied into the receipt.
//! - `Mode::Const`: supported Oracle policy mode.
//! - `Scope::Const`: scope of the bounded supported mocha subset.
//! - `Command::Const`, `Prerequisites::Const` and `Acceptance::Const`: the
//!   full VS Code unit-test harness command, prerequisites and acceptance
//!   criteria.

#[path = "Contract/Acceptance.rs"]
pub mod Acceptance;

#[path = "Contract/Cases.rs"]
pub mod Cases;

#[path = "Contract/Command.rs"]
pub mod Command;

#[path = "Contract/Mode.rs"]
pub mod Mode;

#[path = "Contract/Prerequisites.rs"]
pub mod Prerequisites;

#[path = "Contract/Receipt.rs"]
pub mod Receipt;

#[path = "Contract/Scope.rs"]
pub mod Scope;
