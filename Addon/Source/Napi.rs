//! # Addon::Napi: napi value helpers
//!
//! ## Contract
//!
//! - `Array::Fn`: builds a JS array of strings.
//! - `Call::Fn`: calls a JS function.
//! - `Check::Fn`: translates a napi status into a result.
//! - `Int::Fn`: creates a JS integer value.
//! - `NewObject::Fn`: creates a JS object value.
//! - `Property::Fn`: reads a named JS property.
//! - `Set::Fn`: writes a named JS property.
//! - `Text::Fn`: creates a JS string value.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub mod Array;

pub mod Call;

pub mod Check;

pub mod Int;

pub mod NewObject;

pub mod Property;

pub mod Set;

pub mod Text;
