//! # ResearchKeys::Boundary: product/driver separation gate
//!
//! ## Contract
//!
//! - `Check::Fn(<LandRoot>) -> Result<Report, String>`: scans every product
//!   Element crate (`Mountain`, `Wind`, `Sky`, `Cocoon`, `Worker`, `Common`,
//!   `Air` and the rest of the product build), refusing any
//!   dependency/import/reference to `Research/Keys`, `ResearchKeys`,
//!   `Keys.json` or `Keys.rs`, any exact `Keys.json`/`Keys.rs` artifact under a
//!   product crate, and any workspace member path naming `Research` or `Keys`.
//! - `MUST` read product manifests, product `Source/**`,
//!   `Configuration/Source/**`, `Configuration/Generated/**` and
//!   `Configuration/Override/**`, and require the typed research fixture
//!   (`Keys.rs`) to live under `Element/Water/Research/Keys` when that research
//!   root exists.
//! - `MUST` skip the product-side `Configuration/Source/Boundary.rs` gate
//!   itself, which must name forbidden artifacts to refuse them.
//! - `MUST` return a deterministic sorted refusal naming every violation.
//!
//! ## Limits
//!
//! - `Maintain` and `Water` are tooling/research trees, not product build
//!   crates, and are not scanned as product planes.
//! - This gate checks separation only; freshness is checked by the Keys
//!   generator tests.

pub mod Check;

pub mod Contract;

pub mod Is_Text;
