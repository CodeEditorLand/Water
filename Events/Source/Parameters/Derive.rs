//! # Parameters::Derive: parameters derived from a Fabric's surfaces
//!
//! ## What this is
//!
//! Procedurally generates the probe parameters from a declared surface list
//! (e.g. `VSCode::Parse` surfaces or a Fabric's `Surface` ports): same defaults
//! as `Parameters::Fn`, with `Surface` set to the supplied ports so coverage
//! is measured against the full dictionary.
//!
//! ## What it refuses
//!
//! - Nothing: an empty port list still yields valid defaults.

/// Derives parameters from `Port` and the addon path.
pub fn Fn(Port:&[String], ProbePath:&str) -> crate::Parameters::Struct {
	let mut Params = crate::Parameters::Fn::Fn(ProbePath);

	Params.Surface = Port.to_vec();

	Params
}
