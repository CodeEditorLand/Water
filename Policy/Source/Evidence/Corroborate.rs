//! # Policy::Evidence::Corroborate: VS Code test corroboration with source spans
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Vec<Evidence>, String>`: parses every `.ts` file
//!   under `<Editor>/src/vs/workbench/api/test` with Rest/OXC (once per file,
//!   shared with `Scenario` via `Tests::For_File::Fn`) and records interactive
//!   API references, `.skip()` calls and `mock`/`stub` uses with exact byte
//!   spans, 1-based line/column and collapsed source text.
//! - `MUST` keep `Interactive` and `Skip` evidence for every file, and keep
//!   `Mock` evidence only in files that also contain an interactive reference.
//! - `MUST` sort evidence by file, span start, kind and name, and dedupe equal
//!   rows.
//! - Refuses an unreadable or unparsable test file (mechanism: `Result` naming
//!   the file).
//!
//! ## Limits
//!
//! - Secondary corroboration only: never changes static effect/strategy rows.
//! - Only the listed interactive API names and the `skip`/`mock`/`stub`
//!   spellings are recognized.
//! - Files outside `src/vs/workbench/api/test` are not scanned.

mod Interactive;

pub mod Evidence;

pub mod Fn;

pub(crate) mod Collect_Program;

mod Collector;

mod Callee_Name;
