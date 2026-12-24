//! # Events::Ring: the in-memory event ring
//!
//! ## Contract
//!
//! - `Armed`: the process-wide probe switch (`Set::Fn`, `Get::Fn`).
//! - `MaxEvents::Fn`: the in-memory ring bound (`WATER_MAX_EVENTS`).
//! - `Store::Fn`: the process-wide store (`Store::State::Struct`).
//! - `Push::Fn`: appends one row, bounded by `MaxEvents`.
//! - `Take::Fn`: takes every row out of the ring.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Armed;

pub mod MaxEvents;

pub mod Push;

pub mod Store;

pub mod Take;
