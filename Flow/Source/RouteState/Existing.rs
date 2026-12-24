//! # Flow::RouteState::Existing: existing ledger carry-forward
//!
//! ## Contract
//!
//! - `Existing_Promoted_Row` is an existing promoted `ProductTile` row carried
//!   forward from a prior ledger.
//! - `Existing_Ledger` holds existing `RouteState.json` fields that survive a
//!   rebuild: promoted rows and the promotion/demotion history.
//! - `Existing_Of` reads optional existing `<Target>/RouteState.json`.
//!
//! ## Limits
//!
//! - A missing ledger yields `None`; malformed JSON, malformed arrays or an
//!   invalid promoted row is refused.

pub(in crate::RouteState) mod Existing_Promoted_Row;

pub(in crate::RouteState) mod Existing_Ledger;

pub(in crate::RouteState) mod Existing_Of;
