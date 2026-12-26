//! # Harness::Harness::ExtHost::Frame::Codec::Take_Frames: Take Frames
//!
//! ## Contract
//!
//! - Leaf `Take_Frames` of `Harness::Harness::ExtHost::Frame::Codec`; the
//!   parent router contract applies.

/// Extracts every complete `PersistentProtocol` frame from `Buffer`.
pub(in crate::Harness::ExtHost) fn Fn(
	Buffer:&mut Vec<u8>,
) -> Result<Vec<(u8, u32, Vec<u8>)>, ()> {

	let mut Out = Vec::new();

	loop {
		if Buffer.len() < HeaderLength {
			break;
		}

		let Type = Buffer[0];

		let ID =
			u32::from_be_bytes([Buffer[1], Buffer[2], Buffer[3], Buffer[4]]);

		let Length =
			u32::from_be_bytes([Buffer[9], Buffer[10], Buffer[11], Buffer[12]])

				as usize;

		if Length > 16 * 1024 * 1024 {
			return Err(());
		}

		if Buffer.len() < HeaderLength + Length {
			break;
		}

		let Body = Buffer[HeaderLength..HeaderLength + Length].to_vec();

		Buffer.drain(..HeaderLength + Length);

		Out.push((Type, ID, Body));
	}

	Ok(Out)
}

use super::super::Contract::HeaderLength::Const as HeaderLength;
