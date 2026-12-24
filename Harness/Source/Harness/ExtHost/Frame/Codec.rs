//! # Harness::Harness::ExtHost::Frame::Codec: frame encoders and splitter
//!
//! ## Contract
//!
//! - `Frame::Fn(Type, Body)`: encodes one VS Code IPC protocol frame.
//! - `Control_Frame::Fn(Body)`: encodes one `Control` frame carrying JSON text.
//! - `Take_Frames::Fn(Buffer)`: extracts every complete `PersistentProtocol`
//!   frame from `Buffer`.

pub mod Control_Frame;

pub mod Frame;

pub mod Take_Frames;
