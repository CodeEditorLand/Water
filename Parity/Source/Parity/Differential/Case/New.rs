//! # Parity::Parity::Differential::Case::New: New
//!
//! ## Contract
//!
//! - Leaf `New` of `Parity::Parity::Differential::Case`; the parent router
//!   contract applies.

impl Struct {

	/// Builds a case with a SHA-256 digest over its canonical fields.
	pub(in crate::Parity::Comparison::Differential) fn New(
		Seed:u64,

		Call:&Call,

		Tile_Result:&str,

		Tile_Error:bool,

		Tile_Chain:&str,

		Kinds:Vec<String>,
	) -> Result<Self, String> {
		let ArgsDigest = Hosted::Digest::Bytes::Fn(Call.Args.as_bytes());

		let UpstreamDigest = Hosted::Digest::Bytes::Fn(
			serde_json::to_string(&json!({
				"Error": Call.Error,
				"Flow": &Call.Flow,
				"Result": &Call.Result,
				"Stack": &Call.Stack,
			}))
			.map_err(|Error| Error.to_string())?
			.as_bytes(),
		);

		let TileDigest = Hosted::Digest::Bytes::Fn(
			serde_json::to_string(&json!({
				"Chain": Tile_Chain,
				"Error": Tile_Error,
				"Result": Tile_Result,
			}))
			.map_err(|Error| Error.to_string())?
			.as_bytes(),
		);

		let Match = Kinds.is_empty();

		let Digest = Hosted::Digest::Bytes::Fn(
			serde_json::to_string(&json!({
				"ArgsDigest": &ArgsDigest,
				"Kinds": &Kinds,
				"Match": Match,
				"Seed": Seed,
				"Surface": &Call.Surface,
				"TileDigest": &TileDigest,
				"UpstreamDigest": &UpstreamDigest,
			}))
			.map_err(|Error| Error.to_string())?
			.as_bytes(),
		);

		Ok(Self {
			Seed,
			Surface:Call.Surface.clone(),
			ArgsDigest,
			UpstreamDigest,
			TileDigest,
			Kinds,
			Match,
			Digest,
		})
	}
}

use serde_json::json;

use super::Struct;

use crate::Parity::Comparison::Differential::Contract::Call::Struct as Call;
