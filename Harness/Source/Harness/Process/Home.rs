//! # Harness::Harness::Process::Home: the crate's own roots
//!
//! ## Contract
//!
//! - `Root::Fn() -> &'static Path`: `Element/Water/Harness` from
//!   `CARGO_MANIFEST_DIR`.
//! - `Rest::Fn() -> PathBuf`: the sibling `Element/Rest` root that owns the
//!   server build; `Rest::Layout::Default` places that compiled custom build at
//!   `Element/Rest/Target/Microsoft/VSCode`.
//! - `Land::Fn() -> PathBuf`: the Land workspace root, two parents above
//!   `Core::Home::Root::Fn()` (`Element/Water`).
//! - `Probe::Fn() -> PathBuf`: `<Land>/Target/debug/probe.node`, where `cargo
//!   build -p Addon` leaves the default addon.
//!
//! ## Limits
//!
//! - Pure path derivation: does not check that any returned path exists.
//! - `Rest` and `Land` fall back to `"."` when the expected parent is absent.

pub mod Land;

pub mod Probe;

pub mod Rest;

pub mod Root;
