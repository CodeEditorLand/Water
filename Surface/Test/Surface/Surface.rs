//! # Surface::Test::Surface::Surface: Surface tests

//! ## Contract
//!
//! - Declares `Fn_Derives_Exact_Names`, `Fn_Refuses_Missing_Schema_Field`,
//!   `Real_Repo_Derives_All_Mapped_Variants`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Surface/Fn_Derives_Exact_Names.rs"]
pub mod Fn_Derives_Exact_Names;

#[path = "Surface/Fn_Refuses_Missing_Schema_Field.rs"]
pub mod Fn_Refuses_Missing_Schema_Field;

#[path = "Surface/Real_Repo_Derives_All_Mapped_Variants.rs"]
pub mod Real_Repo_Derives_All_Mapped_Variants;
