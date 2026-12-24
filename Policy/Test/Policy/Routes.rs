//! # Policy::Test::Policy::Routes: Routes tests

//! ## Contract
//!
//! - Declares `RouteRowsCoverShapesAndDictionaryNodes`, `MissingDictionaryKeepsShapeRows`, `RefusesMalformedDictionary`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod RouteRowsCoverShapesAndDictionaryNodes;
pub mod MissingDictionaryKeepsShapeRows;
pub mod RefusesMalformedDictionary;
