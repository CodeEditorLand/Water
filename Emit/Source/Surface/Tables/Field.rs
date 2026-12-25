//! # Emit::Tables::Field: Field category
//!
//! ## Contract
//!
//! - Declares `Count_Field`, `Flag_Field`, `Optional_Text`, `Read_Optional`,
//!   `Text_Field`; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Count_Field;

pub mod Flag_Field;

pub mod Optional_Text;

pub mod Read_Optional;

pub mod Text_Field;
