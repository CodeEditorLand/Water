//! # Flow::Test::Promotion::Refuse: Refuse tests

//! ## Contract
//!
//! - Declares `Refuses_Missing_Corroboration`, `Refuses_Red_Route_Gate`,
//!   `Refuses_DriverCandidate_Promotion`,
//!   `Refuses_Non_Independent_Corroboration`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Refuse/Refuses_Missing_Corroboration.rs"]
pub mod Refuses_Missing_Corroboration;

#[path = "Refuse/Refuses_Red_Route_Gate.rs"]
pub mod Refuses_Red_Route_Gate;

#[path = "Refuse/Refuses_DriverCandidate_Promotion.rs"]
pub mod Refuses_DriverCandidate_Promotion;

#[path = "Refuse/Refuses_Non_Independent_Corroboration.rs"]
pub mod Refuses_Non_Independent_Corroboration;
