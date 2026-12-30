//! # Parameters::Derive: parameters derived from a Fabric's surfaces
//!
//! ## Contract
//!
//! - `Fn(Port:&[String], ProbePath:&str) -> crate::Parameters::Struct`: builds
//!   `Parameters::Fn::Fn(ProbePath)` and replaces `Surface` with `Port`.
//! - `MUST` keep every other field on the environment-derived default, so
//!   coverage is measured against the full supplied dictionary.
//! - Refuses nothing: an empty port list still yields valid defaults
//!   (mechanism: returns the struct directly).
//!
//! ## Limits
//!
//! - Does not validate port names against the schema or the dictionary.
//! - The other fields still come from the process environment, not from the
//!   Fabric.

/// Derives parameters from `Port` and the addon path.
pub fn Fn(Port:&[String], ProbePath:&str) -> crate::Parameters::Struct {

	let mut Params = crate::Parameters::Fn::Fn(ProbePath);

	Params.Surface = Port.to_vec();

	Params
}
