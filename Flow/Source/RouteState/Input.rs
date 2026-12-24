//! # Flow::RouteState::Input: ledger input readers
//!
//! ## Contract
//!
//! - `Policy_Row` is a `Policy.json` surface row reduced to the fields the
//!   switch needs.
//! - `Corroboration_Row` is a `Corroboration.json` row reduced to the fields
//!   the switch needs.
//! - `Target_Dir` resolves the directory holding `Coverage.json` /
//!   `RouteState.json`.
//! - `Strings_Of` reads string arrays from a JSON object.
//! - `Policy_Of` reads `<Target>/Policy.json` `surfaces[]` rows.
//! - `Unobservable_Of` reads optional `<Target>/Unobservable.json` rows.
//! - `Corroboration_Of` reads optional `Corroboration.json` rows.
//! - `Routes_Of` reads route/variant rows from `<Target>/Policy.json` `routes`
//!   or the canonical `Policy::RouteRecord` table.
//!
//! ## Limits
//!
//! - Missing optional files yield empty maps and a `false` presence flag;
//!   malformed rows are refused.

pub(in crate::RouteState) mod Policy_Row;

pub(in crate::RouteState) mod Corroboration_Row;

pub(in crate::RouteState) mod Target_Dir;

pub(crate) mod Strings_Of;

pub(in crate::RouteState) mod Policy_Of;

pub(in crate::RouteState) mod Unobservable_Of;

pub(in crate::RouteState) mod Corroboration_Of;

pub(in crate::RouteState) mod Routes_Of;
