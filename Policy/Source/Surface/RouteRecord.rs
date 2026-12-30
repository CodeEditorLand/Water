//! # Policy::Surface::RouteRecord: build-organization route and variant coverage rows
//!
//! ## Contract
//!
//! - `Rows() -> Vec<Row>` enumerates every named route `R1`-`R43`, the full
//!   `Shell(4) x Workbench(6) x ExtensionHost(5) x Transport(9)` combination
//!   grid (all `1080` rows; `120` valid and `960` invalid with the exact
//!   `Invalid_Route: <Field>=<value>: <reason>` invariant refusal), every
//!   Mountain `Route.rs` profile (`39`) and every `.env.Land.*` overlay (`13`).
//!   Rows are sorted by `ID` and no configuration is discarded.
//! - `Policy_Rows() -> Vec<Policy_Row>` projects every record row into a Policy
//!   route row with `Strategy`, `Reason`, `Witness`, `Evidence` and a
//!   deterministic SHA-256 `Digest`.
//! - `Document() -> Value` renders `Routes.json` with `schema`, `basis`,
//!   `dimensions`, `invariants`, `counts`, `rows` and the `routes` alias.
//! - `Invariants() -> &'static [&'static str]` returns the invariant rule texts
//!   used by the combination validator and emitted route table.
//! - `MUST` keep the spec tables aligned with
//!   `Mountain/Configuration/Source/Route.rs` (`PRESETS` 23, `PROFILES` 39,
//!   `OVERLAYS` 13) and the notes (`R1`-`R43`, `120` valid combinations).
//! - Refuses nothing at this level: pure deterministic data (mechanism:
//!   explicit spec tables).
//!
//! ## Categories
//!
//! - `Spec` groups the specification tables, row types and invariant texts:
//!   `Constants`, `Row`, `Policy_Row` and `Invariants`.
//! - `Generate` groups the row generators and document renderer: `Rows`,
//!   `Policy_Rows` and `Document`.
//! - `Internal` is a private category holding the internal `Combination` and
//!   `Named_Rows` helpers; it is not re-exported publicly, while the private
//!   import below keeps the original `RouteRecord::Combination` and
//!   `RouteRecord::Named_Rows` paths available to descendant modules.
//!
//! `Spec` and `Generate` are public and re-exported at this root, so every
//! original public path (`RouteRecord::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - The four core dimensions are the Variants note's six Workbench and five
//!   ExtensionHost spellings; finer values (`Embedded`, `RemoteWeb`,
//!   `CocoonInProcess`, `WebWorker`) appear in the named `R1`-`R43` rows and
//!   profiles/overlays so they are preserved without changing the `120` valid
//!   combination count.
//! - Does not read `Mountain/Configuration/Source/Route.rs` or the notes at
//!   runtime; the explicit tables mirror them and are pinned by tests.
//! - `Named_Rows` is a route inventory, not a work queue: `Gate` and `Invalid`
//!   statuses describe Mountain's current wiring and the combination
//!   invariants. `Check::Fn` gates the authored tables before a route document
//!   is generated; it never promotes a `Gate` row.

pub mod Spec;

pub mod Generate;

mod Internal;

pub use Spec::*;

pub use Generate::*;

use Internal::{Combination, Named_Rows};
