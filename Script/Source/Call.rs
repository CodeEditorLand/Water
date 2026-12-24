//! # Script::Call: the `Runtime.callFunctionOn` function declaration
//!
//! ## Contract
//!
//! - `Text:&str`: compiled `Call/Call.ts` (Rest, build time); the function
//!   declaration `function Call(this, Probe) { return this(Probe); }` passed as
//!   `Runtime.callFunctionOn`'s `functionDeclaration`.
//! - Refuses a missing or uncompilable source (mechanism: `Compile::Probe!`
//!   macro fails the build).
//!
//! ## Limits
//!
//! - Only the declaration: the function to invoke is supplied as `this` by the
//!   caller's `objectId`.

mod Source;

/// Compiled `Call.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Call/Call.ts");
