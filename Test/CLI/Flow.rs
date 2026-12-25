//! # Water::Test::CLI::Flow: Flow tests

//! ## Contract
//!
//! - Declares `flow_parses_live_flag`, `flow_live_defaults_off`,
//!   `flow_parses_live_with_max_passes`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Flow/flow_parses_live_flag.rs"]
pub mod flow_parses_live_flag;

#[path = "Flow/flow_live_defaults_off.rs"]
pub mod flow_live_defaults_off;

#[path = "Flow/flow_parses_live_with_max_passes.rs"]
pub mod flow_parses_live_with_max_passes;
