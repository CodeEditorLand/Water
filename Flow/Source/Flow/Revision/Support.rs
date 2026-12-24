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

pub(in crate::Flow::Revision) mod Latest;

pub(in crate::Flow::Revision) mod Sources;

pub(in crate::Flow::Revision) mod Dts_Path;

pub(in crate::Flow::Revision) mod File_SHA;
