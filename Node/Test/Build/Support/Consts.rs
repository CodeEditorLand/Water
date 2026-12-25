//! # Node::Test::Build::Support::Consts: Consts fixtures

//! ## Contract
//!
//! - Declares `FALLBACK_REALM`, `FALLBACK_EXECUTION_SETUP`,
//!   `FALLBACK_EXECUTION_TAIL`, `CONFIGURE`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Consts/FALLBACK_REALM.rs"]
pub mod FALLBACK_REALM;

#[path = "Consts/FALLBACK_EXECUTION_SETUP.rs"]
pub mod FALLBACK_EXECUTION_SETUP;

#[path = "Consts/FALLBACK_EXECUTION_TAIL.rs"]
pub mod FALLBACK_EXECUTION_TAIL;

#[path = "Consts/CONFIGURE.rs"]
pub mod CONFIGURE;
