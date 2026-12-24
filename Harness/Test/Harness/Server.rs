//! # Harness::Test::Harness::Server: Server tests

//! ## Contract
//!
//! - Declares `Server_Entry_Prefers_Serve_Then_Server_Main`, `Server_Root_Refuses_Missing_Tree`, `Server_Target_Uses_Rest_Default_Layout`, `Server_Reusable_Tree_Requires_Entry_And_Manifest`, `Server_Reusable_Resolves_Rest_Target_Tree`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Server_Entry_Prefers_Serve_Then_Server_Main;
pub mod Server_Root_Refuses_Missing_Tree;
pub mod Server_Target_Uses_Rest_Default_Layout;
pub mod Server_Reusable_Tree_Requires_Entry_And_Manifest;
pub mod Server_Reusable_Resolves_Rest_Target_Tree;
