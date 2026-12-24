//! # Emit::Emit::Support::Rows: resolved row and shortcut helpers
//!
//! ## Contract
//!
//! - Declares `RowData`, `Shortcuts_Of` and `ShortcutRow`; each child owns one
//!   row or shortcut concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod RowData;

pub(in super::super) mod Shortcuts_Of;

pub(in super::super) mod ShortcutRow;
