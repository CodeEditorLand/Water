//! # Harness::Test::Harness::ExtHost::ExtHost_Frame_Encodes_Control_Header_And_Body: ExtHost_Frame_Encodes_Control_Header_And_Body
//!
//! ## Contract
//!
//! - Leaf `ExtHost::ExtHost_Frame_Encodes_Control_Header_And_Body` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `ExtHost::Frame` and `Control_Frame` encode a 13-byte control header
/// and body.
#[test]
fn Fn() {
	let Frame = ExtHost::Frame::Codec::Frame::Fn(2, b"hi");

	assert_eq!(Frame.len(), 13 + 2);

	assert_eq!(Frame[0], 2);

	assert_eq!(&Frame[1..9], &[0u8; 8]);

	assert_eq!(
		u32::from_be_bytes([Frame[9], Frame[10], Frame[11], Frame[12]]),
		2
	);

	assert_eq!(&Frame[13..], b"hi");

	let Control =
		ExtHost::Frame::Codec::Control_Frame::Fn(r#"{"type":"auth"}"#);

	assert_eq!(Control[0], 2);

	assert_eq!(&Control[13..], br#"{"type":"auth"}"#);
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};
