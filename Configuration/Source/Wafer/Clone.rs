//! # Wafer::Clone: child chip on re-entry
//!
//! ## Contract
//!
//! - `Fn(Base:&Wafer::Struct, Depth:u16, Flow:&str, MaxDepth:u16) ->
//!   Result<Wafer::Struct, String>`: creates a child chip `<Base.ID>@<Depth>`
//!   with `Parent = Some(Base.ID)`, `Depth` and `Flow`, appends
//!   `Clone:<Base.ID>:<Flow>` to `Evidence`, and re-seals `Digest`.
//! - `MUST` refuse `Depth == 0` or `Depth > MaxDepth` with
//!   `Err("Depth_Exceeded")` (mechanism: `Result` guard).
//!
//! ## Limits
//!
//! - Copies every other field from `Base` unchanged; it does not transition the
//!   state or check that the port is already on the call stack.

/// Creates a child Wafer for `Base` at `Depth`.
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

	Child.Digest = crate::Wafer::Transition::Digest_Of::Fn(&Child);

	Ok(Child)
}
