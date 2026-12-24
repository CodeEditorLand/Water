//! # ResearchKeys::Keys::Row: row and signature builders
//!
//! ## Contract
//!
//! - `Row_Of::Fn(Kind, Key, Source, Shape, Method, Signature)`: builds one
//!   research row with the fixed gate and provenance.
//! - `Method_Signature::Fn(Value, Method, Label)`: builds the Protocol method
//!   signature from its ledger params and return.
//! - `API_Signature::Fn(Value, Name, Returns, Label)`: builds the Schema API
//!   function signature from its ledger params and return.

pub mod API_Signature;

pub mod Method_Signature;

pub mod Row_Of;
