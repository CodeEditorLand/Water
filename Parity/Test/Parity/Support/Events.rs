//! # Parity::Test::Parity::Support::Events: Events fixtures

//! ## Contract
//!
//! - Declares `Event`, `Event_Flow`, `Event_Sample`, `Write_Events_Harness`,
//!   `Write_Optional`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Events/Event.rs"]
pub mod Event;

#[path = "Events/Event_Flow.rs"]
pub mod Event_Flow;

#[path = "Events/Event_Sample.rs"]
pub mod Event_Sample;

#[path = "Events/Write_Events_Harness.rs"]
pub mod Write_Events_Harness;

#[path = "Events/Write_Optional.rs"]
pub mod Write_Optional;
