//! # Harness::Harness::Stage::Activate::Protocol::Frame: Frame
//!
//! ## Contract
//!
//! - Leaf `Frame` of `Harness::Harness::Stage::Activate::Protocol`; the parent
//!   router contract applies.

/// Encodes one `PersistentProtocol` frame.
pub fn Fn(Type:u8, ID:u32, AckID:u32, Body:&[u8]) -> Vec<u8> {

	let mut Out = Vec::with_capacity(13 + Body.len());

	Out.push(Type);

	Out.extend_from_slice(&ID.to_be_bytes());

	Out.extend_from_slice(&AckID.to_be_bytes());

	Out.extend_from_slice(&(Body.len() as u32).to_be_bytes());

	Out.extend_from_slice(Body);

	Out
}
