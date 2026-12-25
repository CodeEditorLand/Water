//! # Harness::Harness::Stage::Activate::Protocol: frame and request codecs
//!
//! ## Contract
//!
//! - `Frame::Fn(Type, ID, AckID, Body)`: encodes one `PersistentProtocol`
//!   frame.
//! - `RPC_Request::Fn(Req, Proxy, Method, Args)`: encodes one `RPCProtocol`
//!   JSON-args request body.
//! - `RPC_Reply_JSON::Fn(Req, Value)`: encodes one `RPCProtocol` `ReplyOKJSON`
//!   body.
//! - `Parse_Request::Fn(Body)`: decodes the common request header.
//! - `Reply_For::Fn(Method)`: harmless reply for a `MainThread*` request.

pub mod Frame;

pub mod Parse_Request;

pub mod Reply_For;

pub mod RPC_Reply_JSON;

pub mod RPC_Request;
