//! # Harness::Harness::Stage::Activate::Protocol::RPC_Request: RPC Request
//!
//! ## Contract
//!
//! - Leaf `RPC_Request` of `Harness::Harness::Stage::Activate::Protocol`; the
//!   parent router contract applies.

/// Encodes one `RPCProtocol` JSON-args request body.
pub fn Fn(Req:u32, Proxy:u8, Method:&str, Args:&Value) -> Vec<u8> {

	let ArgsText =
		serde_json::to_string(Args).unwrap_or_else(|_| "[]".to_string());

	let MethodBytes = Method.as_bytes();

	let mut Out = Vec::with_capacity(
		1 + 4 + 1 + 1 + MethodBytes.len() + 4 + ArgsText.len(),
	);

	Out.push(Request);

	Out.extend_from_slice(&Req.to_be_bytes());

	Out.push(Proxy);

	Out.push(MethodBytes.len() as u8);

	Out.extend_from_slice(MethodBytes);

	Out.extend_from_slice(&(ArgsText.len() as u32).to_be_bytes());

	Out.extend_from_slice(ArgsText.as_bytes());

	Out
}

use serde_json::Value;

use super::super::Contract::Request::Const as Request;
