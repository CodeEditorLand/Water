//! # Harness::Harness::Stage::Activate::Protocol::RPC_Reply_JSON: RPC Reply JSON
//!
//! ## Contract
//!
//! - Leaf `RPC_Reply_JSON` of `Harness::Harness::Stage::Activate::Protocol`;
//!   the parent router contract applies.

/// Encodes one `RPCProtocol` `ReplyOKJSON` body.
pub fn Fn(Req:u32, Value:&Value) -> Vec<u8> {

	let Text =
		serde_json::to_string(Value).unwrap_or_else(|_| "null".to_string());

	let mut Out = Vec::with_capacity(1 + 4 + 4 + Text.len());

	Out.push(Reply);

	Out.extend_from_slice(&Req.to_be_bytes());

	Out.extend_from_slice(&(Text.len() as u32).to_be_bytes());

	Out.extend_from_slice(Text.as_bytes());

	Out
}

use serde_json::Value;

use super::super::Contract::Reply::Const as Reply;
