//! # Fabric::Strand: every legal path between two ports
//!
//! ## Contract
//!
//! - `Fn(Fabric:&crate::Fabric::Struct, From:&str, To:&str, MaxDepth:usize) ->
//!   Vec<Vec<String>>`: depth-first enumerates simple paths from `From` to `To`
//!   over `Fabric.Wire`, bounded by `MaxDepth`, and sorts them shortest first
//!   by path length.
//! - `MUST NOT` revisit a port already on the current path; cycles are skipped
//!   (mechanism: `Path` membership check in `Walk`).
//! - `MUST NOT` extend a branch past `MaxDepth` (mechanism: `Remaining == 0`
//!   early return).
//!
//! ## Limits
//!
//! - Treats wire cost only as annotation and ignores it when enumerating or
//!   ranking.
//! - Does not deduplicate paths or validate that `From` and `To` exist; returns
//!   no zero-length path when `From == To`.

/// Enumerates legal paths from `From` to `To`, shortest first.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	From:&str,

	To:&str,

	MaxDepth:usize,
) -> Vec<Vec<String>> {

	let mut Out:Vec<Vec<String>> = Vec::new();

	let mut Path = vec![From.to_string()];

	Walk::Fn(Fabric, From, To, MaxDepth, &mut Path, &mut Out);

	Out.sort_by_key(|Item| Item.len());

	Out
}

#[path = "Strand/Walk.rs"]
mod Walk;
