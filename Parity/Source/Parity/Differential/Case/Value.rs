//! # Parity::Parity::Differential::Case::Value: Value
//!
//! ## Contract
//!
//! - Leaf `Value` of `Parity::Parity::Differential::Case`; the parent router
//!   contract applies.

impl Struct {

	/// Canonical JSON value for the receipt.
	pub(in crate::Parity::Comparison::Differential) fn Value(&self) -> Value {
		json!({
			"ArgsDigest": self.ArgsDigest,
			"Digest": self.Digest,
			"Kinds": self.Kinds,
			"Match": self.Match,
			"Seed": self.Seed,
			"Surface": self.Surface,
			"TileDigest": self.TileDigest,
			"UpstreamDigest": self.UpstreamDigest,
		})
	}
}

use serde_json::{Value, json};

use super::Struct;
