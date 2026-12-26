//! # Core::Surface::Identity::Kind: callable or field surface kind
//!
//! ## Contract
//!
//! - `Enum`: whether a surface is callable or a registry field slot.
//! - `As_Str::Fn` (in the `As_Str` child) renders the stable lowercase label
//!   for reports.
//!
//! ## Limits
//!
//! - Two variants only; it carries no schema metadata.

pub mod As_Str;

/// Whether a surface is callable or a registry field slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {

	/// A callable method or exported API function.
	Callable,

	/// A non-callable registry field slot.
	Field,
}
