//! # Policy::Contract::Rules::Constants: classification rule constants
//!
//! ## Contract
//!
//! - `Picker_Types`, `URI_Types` and `Edit_Types` are parameter type name sets.
//! - `Interactive_Channels`, `Service_Channels` and `Notify_Channels` are
//!   channel name sets and the service-interface capability table.
//!
//! ## Limits
//!
//! - The sets are explicit constants; the matcher reads them by name.

pub mod Picker_Types;

pub mod URI_Types;

pub mod Edit_Types;

pub mod Interactive_Channels;

pub mod Service_Channels;

pub mod Notify_Channels;
