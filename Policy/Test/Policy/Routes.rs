//! # Policy::Test::Policy::Routes: Routes tests

//! ## Contract
//!
//! - Declares `RouteRowsCoverShapesAndDictionaryNodes`,
//!   `MissingDictionaryKeepsShapeRows`, `RefusesMalformedDictionary`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Routes/RouteRowsCoverShapesAndDictionaryNodes.rs"]
pub mod RouteRowsCoverShapesAndDictionaryNodes;

#[path = "Routes/MissingDictionaryKeepsShapeRows.rs"]
pub mod MissingDictionaryKeepsShapeRows;

#[path = "Routes/RefusesMalformedDictionary.rs"]
pub mod RefusesMalformedDictionary;
