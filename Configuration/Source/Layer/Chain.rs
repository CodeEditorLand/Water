//! # LibraryWater::Layer::Chain: order the chain and trace the onion
//!
//! ## Contract
//!
//! - `Fn::Fn(Layer:&[crate::Layer::Struct]) ->
//!   Result<Vec<crate::Layer::Struct>, String>`: returns the layers sorted
//!   ascending by `Precedence` (stable sort).
//! - `Trace::Fn(Layer:&[crate::Layer::Struct]) -> Result<Vec<String>, String>`:
//!   returns `enter:<Precedence>:<Kind>:<Handler>` for each layer in ascending
//!   precedence, then `provider`, then `exit:<Precedence>:<Kind>:<Handler>` in
//!   descending precedence.
//! - Refuses duplicate `Precedence` with `Precedence_Collision` (mechanism:
//!   `Result` after the sorted adjacent-pair scan).
//!
//! ## Limits
//!
//! - Does not validate `Kind`, `State`, `Handler`, or `Digest` values.
//! - Does not deduplicate layers or renumber precedence.
//! - `Trace` propagates `Fn`'s collision refusal unchanged.

#[path = "Chain/Fn.rs"]
pub mod Fn;

#[path = "Chain/Trace.rs"]
pub mod Trace;
