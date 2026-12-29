//! # Water::Test::CLI::Freeze: Freeze tests

//! ## Contract
//!
//! - Declares `refuses_frozen_generation_verbs`,
//!   `allows_read_only_emit_check_and_other_verbs` and
//!   `refuses_before_dispatch_without_writing`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Freeze/refuses_frozen_generation_verbs.rs"]
pub mod refuses_frozen_generation_verbs;

#[path = "Freeze/allows_read_only_emit_check_and_other_verbs.rs"]
pub mod allows_read_only_emit_check_and_other_verbs;

#[path = "Freeze/refuses_before_dispatch_without_writing.rs"]
pub mod refuses_before_dispatch_without_writing;
