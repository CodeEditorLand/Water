//! # WaterSchema::Schema: the VS Code TypeScript schema parser (placeholder)
//!
//! ## What this is
//!
//! Stub for parsing VS Code's `languageFeatures.ts` and `extHost.api.impl.ts`
//! into the Water surface schema. No implementation yet.
//!
//! ## What it refuses
//!
//! - Always: `Not_Implemented` until the parser lands.

/// Parses the VS Code TypeScript schema from `LanguageFeatures` and `ExtHost`
/// and writes the derived schema under `Out`; placeholder returning
/// `Not_Implemented`.
pub fn Fn(LanguageFeatures:&std::path::Path, ExtHost:&std::path::Path, Out:&std::path::Path) -> Result<usize, String> {
	let _ = (LanguageFeatures, ExtHost, Out);

	Err("Not_Implemented".into())
}
