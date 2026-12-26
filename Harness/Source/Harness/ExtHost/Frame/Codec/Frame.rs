//! # Harness::Harness::ExtHost::Frame::Codec::Frame: Frame
//!
//! ## Contract
//!
//! - Leaf `Frame` of `Harness::Harness::ExtHost::Frame::Codec`; the parent
//!   router contract applies.

/// Encodes one VS Code IPC protocol frame.
pub fn Fn(Type:u8, Body:&[u8]) -> Vec<u8> {

	let mut Out = Vec::with_capacity(HeaderLength + Body.len());

	Out.push(Type);

	Out.extend_from_slice(&0u32.to_be_bytes());

	Out.extend_from_slice(&0u32.to_be_bytes());

	Out.extend_from_slice(&(Body.len() as u32).to_be_bytes());

	Out.extend_from_slice(Body);

	Out
}

use super::super::Contract::HeaderLength::Const as HeaderLength;
