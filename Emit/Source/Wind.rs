//! # Emit::Wind: Wind's typed TypeScript surface tree
//!
//! ## Contract
//!
//! - `Write_Wind(<Wind>, <WaterDir>) -> Result<usize, String>` delegates to
//!   `SurfaceTree::Write_Element(<Wind>, <WaterDir>, "Wind")`, which reads
//!   `<WaterDir>/SurfaceTable.json` (the shared `Core::Surface::Table` identity
//!   rows) and writes `<Wind>/Configuration/Generated/SurfaceTable.ts` and
//!   `Module.ts`, returning the number of generated files emitted.
//! - `MUST` emit `SurfaceTable.ts` with the exact shared `SURFACE_TABLE` rows,
//!   a `SurfaceRow` interface, a literal `SurfaceID` union derived from the
//!   rows, `SURFACE_IDS`, a `SURFACE_BY_ID` registry and `FindSurface`.
//! - `MUST` scaffold `<Wind>/Configuration/Override/README.md` when the
//!   override root has no README; authored override files are never
//!   overwritten.
//! - `MUST` write a sorted `.Water_Emit.json` manifest and remove stale files
//!   recorded in the previous manifest while preserving non-manifest files.
//! - Refuses a missing/malformed `SurfaceTable.json`, a duplicate row ID, a
//!   non-schema surface row shape, or a non-callable/non-field kind (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Emits only the shared surface identity table and its module index; per
//!   channel/command/route tables remain follow-up emitters.
//! - Does not parse or typecheck TypeScript; the Element's own `tsconfig.check`
//!   verifies the generated tree.
//!
//! Because: every TypeScript Element shares one `SurfaceTree` emitter, so the
//! generated surface trees cannot drift by copy-paste.

use std::path::Path;

/// Writes Wind's generated surface tree and returns the number of files
/// emitted.
pub fn Write_Wind(Wind:&Path, WaterDir:&Path) -> Result<usize, String> {

	crate::SurfaceTree::Write_Element(Wind, WaterDir, "Wind")
}
