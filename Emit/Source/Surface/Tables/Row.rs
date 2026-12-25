//! # Emit::Tables::Row: Row category
//!
//! ## Contract
//!
//! - Declares `PolicyRow`, `Protocol`, `ProtocolCounts`, `ProtocolShape`,
//!   `ShortcutRow`, `UI`, `UIRow`; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod PolicyRow;

pub mod Protocol;

pub mod ProtocolCounts;

pub mod ProtocolShape;

pub mod ShortcutRow;

pub mod UI;

pub mod UIRow;
