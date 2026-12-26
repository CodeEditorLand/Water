//! # Harness::Harness::ExtHost::Frame::Codec::Control_Frame: Control Frame
//!
//! ## Contract
//!
//! - Leaf `Control_Frame` of `Harness::Harness::ExtHost::Frame::Codec`; the
//!   parent router contract applies.

/// Encodes one `Control` frame carrying JSON text.
pub fn Fn(Body:&str) -> Vec<u8> { Frame::Fn(Control, Body.as_bytes()) }

use super::Frame;

use crate::Harness::ExtHost::Frame::Contract::Control::Const as Control;
