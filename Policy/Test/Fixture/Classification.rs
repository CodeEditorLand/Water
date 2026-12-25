//! # Policy::Test::Fixture::Classification: Classification tests

//! ## Contract
//!
//! - Declares `WrapperChainAtoBtoHostIsInteractiveMock`,
//!   `CommandHandlerToPickerChannelIsInteractiveMock`,
//!   `PureSurfaceWithoutObservedEvidence`,
//!   `ObservedStackEdgeChangesClassification`, `ObservedPermutationInvariance`,
//!   `RefusesMalformedEvents`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Classification/WrapperChainAtoBtoHostIsInteractiveMock.rs"]
pub mod WrapperChainAtoBtoHostIsInteractiveMock;

#[path = "Classification/CommandHandlerToPickerChannelIsInteractiveMock.rs"]
pub mod CommandHandlerToPickerChannelIsInteractiveMock;

#[path = "Classification/PureSurfaceWithoutObservedEvidence.rs"]
pub mod PureSurfaceWithoutObservedEvidence;

#[path = "Classification/ObservedStackEdgeChangesClassification.rs"]
pub mod ObservedStackEdgeChangesClassification;

#[path = "Classification/ObservedPermutationInvariance.rs"]
pub mod ObservedPermutationInvariance;

#[path = "Classification/RefusesMalformedEvents.rs"]
pub mod RefusesMalformedEvents;
