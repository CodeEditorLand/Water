//! # Emit::Wind: Wind's typed TypeScript surface tree
//!
//! ## Contract
//!
//! - `Write_Wind(<Wind>, <WaterDir>) -> Result<usize, String>` delegates to
//!   `SurfaceTree::Write_Element::Fn(<Wind>, <WaterDir>, "Wind")` for explicit
//!   callers. Wind no longer consumes a generated tree and `Emit::Fn` does not
//!   call this delegate (`SurfaceTree::Elements::Fn()` is empty); the function
//!   remains for direct use and contract tests. It reads
//!   `<WaterDir>/SurfaceTable.json` (the shared
//!   `Core::Surface::Artifact::Table::Fn` identity rows) and writes
//!   `<Wind>/Configuration/Generated/SurfaceTable.ts` and `Module.ts`,
//!   returning the number of generated files emitted.
//! - `MUST` emit `SurfaceTable.ts` with the product-filtered shared rows, a
//!   `SurfaceRow` interface, a literal `SurfaceID` union derived from the rows,
//!   `SURFACE_IDS`, a `SURFACE_BY_ID` registry and `FindSurface` through the
//!   TypeScript machine (OXC parse/render plus the tsrs gate).
//! - `MUST` scaffold `<Wind>/Configuration/Override/README.md` when the
//!   override root has no README; authored override files are never
//!   overwritten.
//! - `MUST` record the emitted file set as typed
//!   `Store::Derived::Kind::WaterEmitState` rows and remove stale files
//!   recorded in the previous typed rows while preserving unrecorded files.
//! - Refuses a missing/malformed `SurfaceTable.json`, a duplicate row ID, a
//!   non-schema surface row shape, or a non-callable/non-field kind (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Emits only the shared surface identity table and its module index; per
//!   channel/command/route tables remain follow-up emitters.
//! - The TypeScript machine parses, renders and typechecks each generated
//!   module; the Element's own `tsconfig.check` still verifies the generated
//!   tree.
//!
//! Because: one `SurfaceTree` emitter existed so generated trees could not
//! drift by copy-paste; Wind dropped its target and no Element consumes it at
//! HEAD, so this module is retained only as the explicit delegate.

/// Writes Wind's generated surface tree and returns the number of files
/// emitted.
pub fn Write_Wind(Wind:&Path, WaterDir:&Path) -> Result<usize, String> {
	crate::SurfaceTree::Write_Element::Fn(Wind, WaterDir, "Wind")
}

use std::path::Path;
