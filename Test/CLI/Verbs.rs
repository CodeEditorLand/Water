//! # Water::Test::CLI::Verbs: Verbs tests

//! ## Contract
//!
//! - Declares `oracle_parses_editor_and_water_dir`,
//!   `corroborate_parses_water_dir`, `route_state_parses_water_dir`,
//!   `routes_parses_water_dir`, `dictionary_parses_water_dir`,
//!   `surface_table_parses_water_dir`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Verbs/oracle_parses_editor_and_water_dir.rs"]
pub mod oracle_parses_editor_and_water_dir;

#[path = "Verbs/corroborate_parses_water_dir.rs"]
pub mod corroborate_parses_water_dir;

#[path = "Verbs/route_state_parses_water_dir.rs"]
pub mod route_state_parses_water_dir;

#[path = "Verbs/routes_parses_water_dir.rs"]
pub mod routes_parses_water_dir;

#[path = "Verbs/dictionary_parses_water_dir.rs"]
pub mod dictionary_parses_water_dir;

#[path = "Verbs/surface_table_parses_water_dir.rs"]
pub mod surface_table_parses_water_dir;
