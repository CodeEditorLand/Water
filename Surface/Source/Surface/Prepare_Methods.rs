//! # Surface::Surface::Prepare_Methods: prepare operation -> protocol method
//!
//! ## Contract
//!
//! - `Fn() -> &'static [(&'static str, &'static str)]`: the prepare operation
//!   -> exact `ExtHostLanguageFeaturesShape` method.
//!
//! ## Limits
//!
//! - Covers only the prepare operations listed here.

/// The prepare operation -> exact `extHost.protocol.ts`
/// `ExtHostLanguageFeaturesShape` method.
pub fn Fn() -> &'static [(&'static str, &'static str)] {

	&[
		("PrepareCallHierarchy", "$prepareCallHierarchy"),

		("PrepareRename", "$resolveRenameLocation"),

		("PrepareTypeHierarchy", "$prepareTypeHierarchy"),
	]
}
