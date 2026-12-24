//! # Flow::Selfcheck: gate sweep over a Water directory
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: runs the gates in fixed order and
//!   writes `<WaterDir>/Selfcheck.json`:
//!   - `coverage`: `Coverage::Coverage::Fn(WaterDir, WaterDir)`.
//!   - `route`: `Coverage::Coverage::Gate::Check::Fn(WaterDir)`; the hard route gate
//!     requires `route/gap == 0` and `unmatched == 0` over the `Coverage.json`
//!     partition (`declared = observed union policySkipped union unobservable
//!     union control union gap`).
//!   - `route_state`: `Flow::RouteState::Check::Fn(WaterDir)` validates the R2P2
//!     ledger (`RouteState.json` or `Target/RouteState.json`), its switch
//!     invariants, corroboration evidence and product boundary.
//!   - `reverse` and `reverse_determinism`: `Reverse::Reverse::Fn::Fn` twice,
//!     comparing the raw bytes of `Reverse.json`.
//!   - `parity` and `parity_determinism`: `Parity::Parity::Fn::Fn::Fn` twice, comparing
//!     the raw bytes of `Parity.json`.
//!   - `naming`: every emitted identifier (reverse stub stems,
//!     `Generated/Water` stems and JSON keys, and exact map rows) must be
//!     present in `Schema.json` or `Dictionary.json`; each `Generated/Water`
//!     map is gated by `Surface::Surface::Gate::Fn` and the Rust identifier set
//!     by `Core::Surface::Name::Gate_All::Fn`.
//!   - `fixture_round_trip`: `Schema::Fixture::Fn` regenerates the two
//!     TypeScript fixtures from `Schema.json`, and `Schema::Schema::Parse::Fn`
//!     reparses them; interfaces and methods must equal the stored model.
//!   - `fixture_determinism`: `Schema::Fixture::Text::Texts::Fn` twice must be
//!     byte-identical.
//!   - `policy`: `<WaterDir>/Policy.json` exists.
//!   - `receipts`: `<WaterDir>/receipts/` exists and holds at least one file.
//!   - `tests`: runs `cargo test --no-fail-fast` for every Water workspace
//!     crate from the workspace root, sums the `test result:` pass/fail counts,
//!     and reports them; skips with a passing detail when invoked from a nested
//!     test/selfcheck (`WATER_SELFCHECK_TESTS` set or runtime
//!     `CARGO_MANIFEST_DIR` equal to this crate's manifest directory).
//! - `MUST` record a failing stage as `ok:false` with its error as `detail` and
//!   continue, so every gate is reported; `ok` is true only when every check
//!   passed.
//! - `MUST` preserve the CLI exit contract: `CLI::Run::Fn` returns `Ok` for
//!   `ok:true` (exit 0) and `Err` for `ok:false` (exit 1 via `Binary`).
//! - Refuses an unwritable `<WaterDir>/Selfcheck.json` (mechanism: `Result` via
//!   `Hosted::JSON::Write`).
//!
//! ## Limits
//!
//! - Gate failures are data (`ok:false`), not `Err`; only the final write can
//!   fail.
//! - The `receipts` check does not distinguish a missing directory from an
//!   empty one: both report `receipts/ missing`.
//! - `Schema.json` is expected to be present in a prepared directory, so the
//!   Editor fallback of `Coverage` is never used.
//! - `naming` requires the Reverse stub directory (reverse runs before it) and
//!   treats `Generated/Water` as optional; it validates identifiers and map
//!   rows, not payload strings such as tiles.
//! - `fixture_round_trip` compares interfaces and methods only: the generated
//!   fixture has no `API` section and `Parse::Fn` returns an empty `API`.
//! - Fixture checks use a unique scratch directory under `std::env::temp_dir()`
//!   and remove it before returning.
//! - The `tests` gate discovers Water crates from `cargo metadata --no-deps`
//!   (manifest path under `Element/Water`) and sets `WATER_SELFCHECK_TESTS=1`
//!   on the child `cargo test`, so a test that calls `Selfcheck::Fn::Fn` does not
//!   recurse.

mod Counter;

pub mod Fn;

mod Gates;

mod Tests;

mod Support;
