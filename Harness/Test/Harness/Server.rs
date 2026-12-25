//! # Harness::Test::Harness::Server: Server tests

//! ## Contract
//!
//! - Declares `Server_Entry_Prefers_Serve_Then_Server_Main`,
//!   `Server_Root_Refuses_Missing_Tree`,
//!   `Server_Target_Uses_Rest_Default_Layout`,
//!   `Server_Reusable_Tree_Requires_Entry_And_Manifest`,
//!   `Server_Reusable_Resolves_Rest_Target_Tree`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Server/Server_Entry_Prefers_Serve_Then_Server_Main.rs"]
pub mod Server_Entry_Prefers_Serve_Then_Server_Main;

#[path = "Server/Server_Root_Refuses_Missing_Tree.rs"]
pub mod Server_Root_Refuses_Missing_Tree;

#[path = "Server/Server_Target_Uses_Rest_Default_Layout.rs"]
pub mod Server_Target_Uses_Rest_Default_Layout;

#[path = "Server/Server_Reusable_Tree_Requires_Entry_And_Manifest.rs"]
pub mod Server_Reusable_Tree_Requires_Entry_And_Manifest;

#[path = "Server/Server_Reusable_Resolves_Rest_Target_Tree.rs"]
pub mod Server_Reusable_Resolves_Rest_Target_Tree;
