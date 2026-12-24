//! # ResearchKeys::Ledger: strict JSON ledger readers
//!
//! ## Contract
//!
//! - `Read::Fn(<WaterDir>, <Relative>) -> Result<Value, String>`: reads an
//!   existing Water ledger through `Hosted::JSON::Read`; missing files are
//!   refused as `Ledger_Missing: <path>` and malformed JSON as
//!   `Ledger_Malformed: <path>: <error>`.
//! - `Object::Fn`, `Array::Fn`, `Strings::Fn`, `Text::Fn`, `Bool::Fn` validate
//!   one JSON field and refuse a wrong type as `Ledger_Malformed: <label>:
//!   <detail>`.
//! - `MUST` keep every refusal path-prefixed and deterministic.
//!
//! ## Limits
//!
//! - No schema inference and no parser for VS Code TypeScript; it reads only
//!   the already-derived JSON ledgers.

pub mod Array;

pub mod Bool;

pub mod Object;

pub mod Read;

pub mod Strings;

pub mod Text;
