//! # Shock::Protocol: WebSocket resolution, framing and one CDP request round-trip
//!
//! ## Contract
//!
//! - `Resolve` resolves the inspector endpoint from `/json/list`.
//! - `Parse` parses the inspector URL.
//! - `Connect` opens the WebSocket with timeouts.
//! - `SendText` and `SendPong` write text and pong frames.
//! - `ReadText` reads one text frame.
//! - `Request` performs one CDP request round-trip.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Connect;

pub mod Parse;

pub mod ReadText;

pub mod Request;

pub mod Resolve;

pub mod SendPong;

pub mod SendText;
