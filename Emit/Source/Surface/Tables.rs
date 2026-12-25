//! # Emit::Tables: typed TypeScript tables from Water's ledger artifacts
//!
//! ## Contract
//!
//! - `Read::Fn(<WaterDir>) -> Result<Tables::Struct, String>`: reads optional
//!   `<WaterDir>/{Policy,Shortcuts,UI,Protocol}.json` into validated, sorted
//!   rows before any file is written; an absent artifact yields `None`.
//! - `Tables::Retain_Product` (on `Tables::Struct`): retains only policy and
//!   shortcut rows whose surface is in the `ProductTile` set supplied by the
//!   caller; `Tables::Surfaces` returns the sorted unique surface names.
//! - `Write::Fn(<Generated>, <Tables::Struct>, <Emitted>) -> Result<usize,
//!   String>`: renders `Policy.ts` (surface -> effect/strategy/channel),
//!   `Shortcuts.ts` (shortcut entry rows), `UI.ts` (scenario rows + counts) and
//!   `Protocol.ts` (shape/method rows + counts) as typed TypeScript through
//!   their sibling `Policy.ts`/`Shortcuts.ts`/`UI.ts`/`Protocol.ts` skeletons:
//!   the TypeScript machine parses each authored skeleton with OXC, replaces
//!   only the table initialiser with a typed `Model::Value::Enum`, renders it
//!   through OXC codegen and typechecks the result with tsrs; records each
//!   emitted filename in `Emitted`, and returns the file count.
//! - `MUST` refuse malformed artifacts before writing any table
//!   (`Policy_Invalid`, `Shortcuts_Invalid`, `UI_Invalid`, `Protocol_Invalid`).
//! - `MUST` sort every table deterministically and keep duplicate keys out.
//!
//! ## Limits
//!
//! - Emits only tables whose source JSON exists; stale cleanup belongs to the
//!   caller's manifest.
//! - Does not render the derived lookup expressions (`POLICY_SURFACES`,
//!   `POLICY_BY_SURFACE`, `SHORTCUT_SURFACES`, `UI_BY_ID`,
//!   `PROTOCOL_SHAPE_BY_NAME`): they are authored in the skeleton so the
//!   machine only patches the data initialisers.
//! - The Element's own `tsconfig.check` still verifies the whole generated
//!   tree.
//!
//! Because: the per-Element surface tree carries one typed row per Water
//! ledger surface so consumers never parse Water's JSON at runtime.
//!
//! Declares `Field`, `Read`, `Row`, `Skeleton`, `Source`, `Tables`, `Value` and
//! `Write`; each leaf owns its item.

pub mod Field;

pub mod Read;

pub mod Row;

pub mod Skeleton;

pub mod Source;

pub mod Tables;

pub mod Value;

pub mod Write;
