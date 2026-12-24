//! # Policy::Evidence::Corroborate::Collector::ImplVisit: Impl
//!
//! ## Contract
//!
//! - Leaf `Collector::ImplVisit` of `Policy::Evidence::Corroborate`; the parent router contract applies.

impl<'a> Visit<'a> for Struct<'a> {
	/// Records `.skip()` calls, `mock`/`stub` calls and interactive callees.
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Name) = Callee_Name(&It.callee) {
			if Name == "skip" {
				self.Add("Skip", "skip", It.span);
			} else if Name == "mock" || Name == "stub" {
				self.Add("Mock", &Name, It.span);
			} else if Interactive.contains(&Name.as_str()) {
				self.Add("Interactive", &Name, It.span);
			}
		}

		walk::walk_call_expression(self, It);
	}

	/// Records `mock` identifier references (e.g. generic `mock<Shape>`).
	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		if It.name.as_str() == "mock" {
			self.Add("Mock", "mock", It.span);
		}

		walk::walk_identifier_reference(self, It);
	}

	/// Records interactive API member references outside calls.
	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		let Name = It.property.name.as_str();

		if Interactive.contains(&Name) {
			self.Add("Interactive", Name, It.span);
		}

		walk::walk_static_member_expression(self, It);
	}

	/// Records `mock<MainThread*Shape>` type references as mock evidence.
	fn visit_ts_type_reference(&mut self, It:&TSTypeReference<'a>) {
		if let TSTypeName::IdentifierReference(Name) = &It.type_name {
			let Text = Name.name.as_str();

			if Text.starts_with("MainThread") && Text.ends_with("Shape") {
				self.Add("Mock", Text, It.span);
			}
		}

		walk::walk_ts_type_reference(self, It);
	}
}

use std::path::Path;
use oxc_ast::ast::{
	CallExpression,
	Expression,
	IdentifierReference,
	Program,
	StaticMemberExpression,
	TSTypeName,
	TSTypeReference,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};
use crate::Test_Source;
use crate::Evidence::Corroborate::Interactive::Const as Interactive;
use crate::Evidence::Corroborate::Evidence::Struct as Evidence;
use crate::Evidence::Corroborate::Collect_Program::Fn as Collect_Program;
use crate::Evidence::Corroborate::Collector::Struct as Collector;
use crate::Evidence::Corroborate::Callee_Name::Fn as Callee_Name;
use super::Struct;
