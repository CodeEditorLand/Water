//! # Wafer::Clone: child chip on re-entry
//!
//! ## What this is
//!
//! When a port is already on the call stack (re-entry, A → B → A), the loop
//! does not recurse infinitely: it creates a child chip `<base>@<depth>` with
//! `Parent`, `Depth` and `Flow` set, and re-seals the digest. Depth is bounded
//! by `MaxDepth`; `0` or over the bound is refused.
//!
//! ## What it refuses
//!
//! - `Depth_Exceeded` when `Depth == 0` or `Depth > MaxDepth`.

/// Creates a clone tile for `Base` at `Depth`.
pub fn Fn(
	Base:&crate::Wafer::Struct,

	Depth:u16,

	Flow:&str,

	MaxDepth:u16,
) -> Result<crate::Wafer::Struct, String> {
	if Depth == 0 || Depth > MaxDepth {
		return Err("Depth_Exceeded".into());
	}

	let mut Child = Base.clone();

	Child.ID = format!("{}@{}", Base.ID, Depth);

	Child.Parent = Some(Base.ID.clone());

	Child.Depth = Depth;

	Child.Flow = Flow.into();

	Child.Evidence.push(format!("Clone:{}:{}", Base.ID, Flow));

	Child.Digest = crate::Wafer::Transition::Digest_Of(&Child);

	Ok(Child)
}
