//! # Flow::RouteState::Switch: R2P2 switch transitions and state names
//!
//! ## Contract
//!
//! - `State_Name(State) -> &'static str`: returns the ledger spelling of a
//!   state.
//! - `State_Parse(Name) -> Option<State>`: parses a ledger state name.
//! - `Emits_Product(State) -> bool`: true only for `ProductTile`.
//! - `Promote(From, To, Corroborated, Gate) -> Result<State, String>`:
//!   validates one R2P2 promotion.
//! - `Demote(From) -> Result<State, String>`: returns a row to `Gap` when its
//!   witness is stale.
//!
//! ## Limits
//!
//! - `Promote` refuses transitions outside the switch chain.

pub mod State_Name;

pub mod State_Parse;

pub mod Emits_Product;

pub mod Promote;

pub mod Demote;
