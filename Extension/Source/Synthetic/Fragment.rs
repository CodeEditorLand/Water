//! # LibraryExtension::Synthetic::Fragment: compiled and generated fragments
//!
//! ## Contract
//!
//! - `Helpers_Text::Const`, `Provider_Text::Const`, `Run_Text::Const` and
//!   `Wrapper_Text::Const`: Rest-compiled `.ts` fragments concatenated into
//!   `extension.js`.
//! - `Generated_Note::Const` and `CallSites_Note::Const`: prose fragments kept
//!   in `Extension/Assets/Synthetic/*.md`.

pub mod CallSites_Note;

pub mod Generated_Note;

pub mod Helpers_Text;

pub mod Provider_Text;

pub mod Run_Text;

pub mod Wrapper_Text;
