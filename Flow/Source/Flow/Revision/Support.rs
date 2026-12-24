//! # Flow::Flow::Revision::Support: revision path and hash helpers
//!
//! ## Contract
//!
//! - `Latest` is the path to `revisions/Latest.json`.
//! - `Sources` resolves the two schema source paths (`Editor` root or its
//!   `src/`).
//! - `Dts_Path` derives the vendored `vscode.d.ts` path from an Editor root.
//! - `File_SHA` hashes each source file with its name, length and bytes.
//!
//! ## Limits
//!
//! - Helpers read only; `File_SHA` hashes missing files as `<missing>`.

#[path = "Support/Latest.rs"]
pub(in crate::Flow::Revision) mod Latest;

#[path = "Support/Sources.rs"]
pub(in crate::Flow::Revision) mod Sources;

#[path = "Support/Dts_Path.rs"]
pub(in crate::Flow::Revision) mod Dts_Path;

#[path = "Support/File_SHA.rs"]
pub(in crate::Flow::Revision) mod File_SHA;
