//! # Core::Join: declared-left-join rows
//!
//! ## Contract
//!
//! - `Plain::Fn(Declared, Observed) -> Vec<Row>`: joins declared and observed
//!   surfaces without metadata.
//! - `Model::Fn(Model, Declared, Observed) -> Vec<Row>`: joins with schema
//!   metadata for kind, namespace and leaf name.
//! - `Meta::Fn(Declared, Observed, Meta) -> Vec<Row>`: joins with explicit
//!   metadata.
//! - `Row::Fn(Surface, Declared, Observed, Meta) -> Row`: builds one join row.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the behaviour.

/// Declared-left-join with explicit metadata.
pub mod Meta;

/// Declared-left-join with schema metadata.
pub mod Model;

/// Declared-left-join rows without metadata.
pub mod Plain;

/// Build one join row.
pub mod Row;
