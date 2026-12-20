//! # ResearchKeys::Row: one research source-key row
//!
//! ## Contract
//!
//! - `Row` carries `{Kind, Key, Source, Shape, Method, Signature, Proposed,
//!   Gate}` plus `Provenance` fixed to `source-key` for every research row.
//! - `MUST` serialize with PascalCase JSON keys matching the Water ledgers.
//! - `MUST` order deterministically (`Kind`, `Key`, `Source`, `Shape`,
//!   `Method`, `Signature`, `Proposed`, `Gate`, `Provenance`).
//!
//! ## Limits
//!
//! - A row is a source-derived candidate only; it never carries `Evidence` or
//!   `Observed` and never declares product truth.

use serde::{Deserialize, Serialize};

/// One research-only source key row.
#[derive(
	Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Row {
	/// Key family (`RPC/Shape`, `API/Type`, `Policy/Surface`, ...).
	pub Kind:String,

	/// Exact key name from the ledger (shape, method, surface, tile, type).
	pub Key:String,

	/// Ledger path and field the key came from.
	pub Source:String,

	/// RPC shape or API namespace, when the key belongs to one.
	pub Shape:String,

	/// RPC or API method name, when the key names one.
	pub Method:String,

	/// Ledger signature text, when the key carries one.
	pub Signature:String,

	/// Whether the source ledger marks the key as proposed.
	pub Proposed:bool,

	/// Gate that governs the key: always the research gate.
	pub Gate:String,

	/// Provenance marker: always `source-key`.
	pub Provenance:String,
}
