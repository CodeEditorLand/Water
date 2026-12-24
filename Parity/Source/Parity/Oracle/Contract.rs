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

pub mod Acceptance;

pub mod Cases;

pub mod Command;

pub mod Mode;

pub mod Prerequisites;

pub mod Receipt;

pub mod Scope;
