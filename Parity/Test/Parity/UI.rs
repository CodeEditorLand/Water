//! # Parity::Test::Parity::UI: UI tests

//! ## Contract
//!
//! - Declares `UI_Receipt_Records_Scenarios_And_UI_Events`,
//!   `UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON`,
//!   `UI_Generate_Refuses_Malformed_Package_JSON`,
//!   `UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback`,
//!   `UI_Receipt_Refuses_Malformed_UI_JSON`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "UI/UI_Receipt_Records_Scenarios_And_UI_Events.rs"]
pub mod UI_Receipt_Records_Scenarios_And_UI_Events;

#[path = "UI/UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON.rs"]
pub mod UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON;

#[path = "UI/UI_Generate_Refuses_Malformed_Package_JSON.rs"]
pub mod UI_Generate_Refuses_Malformed_Package_JSON;

#[path = "UI/UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback.rs"]
pub mod UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback;

#[path = "UI/UI_Receipt_Refuses_Malformed_UI_JSON.rs"]
pub mod UI_Receipt_Refuses_Malformed_UI_JSON;
