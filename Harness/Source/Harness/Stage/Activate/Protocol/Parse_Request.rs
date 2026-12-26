//! # Harness::Harness::Stage::Activate::Protocol::Parse_Request: Parse Request
//!
//! ## Contract
//!
//! - Leaf `Parse_Request` of `Harness::Harness::Stage::Activate::Protocol`; the
//!   parent router contract applies.

/// Decodes the common request header (`type`, request id, proxy id, method)
/// from a JSON-args or mixed-args request body.
pub fn Fn(Body:&[u8]) -> Option<(u32, u8, String)> {

	if Body.len() < 7 {
		return None;
	}

	let Type = Body[0];

	if Type < 1 || Type > 4 {
		return None;
	}

	let Req = u32::from_be_bytes([Body[1], Body[2], Body[3], Body[4]]);

	let Proxy = Body[5];

	let Length = Body[6] as usize;

	if Body.len() < 7 + Length {
		return None;
	}

	Some((
		Req,

		Proxy,

		String::from_utf8_lossy(&Body[7..7 + Length]).to_string(),
	))
}
