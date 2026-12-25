//! # Water::Test::Assembly::Shared: Shared tests

//! ## Contract
//!
//! - Declares `Shared_Path_Normalises_Relates_And_Slugs`,
//!   `Token_Splits_Matches_Plural_And_Keys`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Shared/Shared_Path_Normalises_Relates_And_Slugs.rs"]
pub mod Shared_Path_Normalises_Relates_And_Slugs;

#[path = "Shared/Token_Splits_Matches_Plural_And_Keys.rs"]
pub mod Token_Splits_Matches_Plural_And_Keys;
