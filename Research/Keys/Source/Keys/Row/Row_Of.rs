//! # ResearchKeys::Keys::Row::Row_Of: Row Of
//!
//! ## Contract
//!
//! - Leaf `Row_Of` of `ResearchKeys::Keys::Row`; the parent router contract
//!   applies.

/// Builds one research row with the fixed gate and provenance.
pub(in crate::Keys) fn Fn(
	Kind:&str,

	Key:&str,

	Source:&str,

	Shape:&str,

	Method:&str,

	Signature:&str,
) -> Row {

	Row {
		Kind:Kind.to_owned(),

		Key:Key.to_owned(),

		Source:Source.to_owned(),

		Shape:Shape.to_owned(),

		Method:Method.to_owned(),

		Signature:Signature.to_owned(),

		Proposed:Key.to_ascii_lowercase().contains("proposed"),

		Gate:Gate::Const.to_owned(),

		Provenance:Provenance::Const.to_owned(),
	}
}

use crate::{
	Keys::Contract::{Gate, Provenance},
	Row::Row,
};
