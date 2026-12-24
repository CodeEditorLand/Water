//! # Coverage::Coverage::Schema: schema source loading
//!
//! ## Contract
//!
//! - `Load_Schema::Fn(WaterDir, Editor)`: reads `<WaterDir>/Schema.json` when
//!   present, otherwise parses the Editor's vendored `languageFeatures.ts` and
//!   `extHost.api.impl.ts` via `Schema`.
//! - `Editor_Paths::Fn(Editor)`: resolves the two schema TypeScript sources
//!   under an Editor root (repo root with `src/`, or the `src/` directory
//!   itself).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Editor_Paths;

pub mod Load_Schema;
