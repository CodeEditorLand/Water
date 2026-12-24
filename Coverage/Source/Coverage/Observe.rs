//! # Coverage::Coverage::Observe: emitted/observed/policy/route readers
//!
//! ## Contract
//!
//! - `Emitted_Of::Fn`: emitted surfaces from exact map rows and generated
//!   Water artifacts.
//! - `Observed_Of::Fn`: observed normalized surfaces from events when present,
//!   otherwise tile receipt surfaces; unmatched ports are kept verbatim.
//! - `Normalize_Port::Fn`: normalizes one observed port through its canonical
//!   runtime identity.
//! - `Policy_Skipped_Of::Fn`: reads `<WaterDir>/Policy.json` rows marked
//!   `Skip`/`Strategy: Skip`.
//! - `Policy_Surfaces_Of::Fn`: reads `<WaterDir>/Policy.json`
//!   `surfaces[].Surface` names.
//! - `Route_Declared_Of::Fn`: candidate surfaces from the dictionary plus
//!   schema namespace methods and exported API functions.
//! - `Unobservable_Of::Fn`: reads optional `<WaterDir>/Unobservable.json` rows
//!   `{Surface, Witness}`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Emitted_Of;

pub mod Normalize_Port;

pub mod Observed_Of;

pub mod Policy_Skipped_Of;

pub mod Policy_Surfaces_Of;

pub mod Route_Declared_Of;

pub mod Unobservable_Of;
