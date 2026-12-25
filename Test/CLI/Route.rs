//! # Water::Test::CLI::Route: Route tests

//! ## Contract
//!
//! - Declares `route_parses_water_dir`, `route_promote_flag_parses`; each child
//!   owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Route/route_parses_water_dir.rs"]
pub mod route_parses_water_dir;

#[path = "Route/route_promote_flag_parses.rs"]
pub mod route_promote_flag_parses;
