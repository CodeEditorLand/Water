//! # Parity::Test::Parity::Support::Text: Text fixtures

//! ## Contract
//!
//! - Declares `Strings`, `Count`, `Digest_File`, `Digest_Bytes`,
//!   `Assert_Digest`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Text/Strings.rs"]
pub mod Strings;

#[path = "Text/Count.rs"]
pub mod Count;

#[path = "Text/Digest_File.rs"]
pub mod Digest_File;

#[path = "Text/Digest_Bytes.rs"]
pub mod Digest_Bytes;

#[path = "Text/Assert_Digest.rs"]
pub mod Assert_Digest;
