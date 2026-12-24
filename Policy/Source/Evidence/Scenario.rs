//! # Policy::Evidence::Scenario: VS Code test scenario metadata with source spans
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Vec<Scenario>, String>`: parses every `.ts` file
//!   under `<Editor>/src/vs/workbench/api/test` with Rest/OXC (once per file,
//!   shared with `Corroborate` via `Tests::For_File::Fn`) and records each
//!   `suite(...)`, `test(...)`, `suite.skip(...)`, `test.skip(...)`,
//!   `suite.only(...)` and `test.only(...)` call whose first argument is a
//!   string literal or an interpolation-free template literal, with exact byte
//!   spans, 1-based line/column, kind (`suite` or `test`) and flags.
//! - `MUST` sort rows by file, span start, kind and name, and dedupe equal
//!   rows.
//! - Refuses an unreadable or unparsable test file (mechanism: `Result` naming
//!   the file).
//!
//! ## Limits
//!
//! - Metadata only: tests are parsed, never executed.
//! - Dynamic titles (identifiers, concatenations, interpolated templates) are
//!   not recorded; only literal titles are kept.
//! - Only the six `suite`/`test` spellings above are recognized.

pub mod Scenario;

pub mod Fn;

pub(crate) mod Collect_Program;

mod Collector;

mod Callee;

mod First_Title;

mod Template_Title;
