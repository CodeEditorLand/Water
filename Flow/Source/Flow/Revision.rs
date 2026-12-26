//! # Flow::Flow::Revision: incremental revisions keyed by source and model
//!
//! ## Contract
//!
//! - `Record` carries `FileSHA` (sha256 over the four schema source files),
//!   `ParserVersion`, `ModelRevision` (sha256 of `Schema.json`), and a
//!   `Surfaces` map of surface id -> fingerprint.
//! - `Load(<WaterDir>) -> Option<Record>`: reads the last revision from
//!   `<WaterDir>/revisions/Latest.json`, returning `None` when absent or
//!   malformed.
//! - `Save(<WaterDir>, <Record>) -> Result<(), String>`: writes
//!   `revisions/Latest.json` and `revisions/<FileSHA>.json`.
//! - `Check(<Editor>, <WaterDir>) -> Result<Value, String>`: compares the
//!   current revision with the loaded one and returns `{resumed, added,
//!   removed, changed, fileSha, parserVersion, modelRevision}`; `resumed` is
//!   true only when fileSha, parserVersion, modelRevision and the surface
//!   fingerprints all match.
//! - `Diff(<Old>, <New>) -> (Vec<String>, Vec<String>, Vec<String>)`: sorted
//!   added, removed and changed surface ids.
//! - `MUST` derive every fact from the parsed schema model; fingerprints copy
//!   exact identifiers and signatures.
//! - Refuses unreadable source or schema files as `Err` naming the path.
//!
//! ## Categories
//!
//! - `State` groups the revision state types: `Parser_Version`, `Record` and
//!   `Fingerprints`.
//! - `Operation` groups the revision operations: `Load`, `Save`, `Current`,
//!   `Check` and `Diff`.
//! - `Internal` is a private category holding the `Support` helpers; it is not
//!   re-exported publicly, while the private import below keeps the original
//!   `Revision::Support` path available to descendant modules.
//!
//! `State` and `Operation` are public and re-exported at this root, so every
//! original public path (`Revision::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - The revision key does not include dictionary or Mountain sources; those
//!   remain owned by their generators.
//! - Fingerprints cover declared surfaces and API methods only, not observed
//!   events.

pub mod State;

pub mod Operation;

mod Internal;

pub use State::*;

pub use Operation::*;

use Internal::Support;
