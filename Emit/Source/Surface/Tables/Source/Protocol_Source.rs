//! # Emit::Tables::Source::Protocol_Source: Renders `Configuration/Generated/Protocol.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::Protocol_Source` of `Emit::Tables`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Value::Method_Value::Fn as Method_Value;
use crate::Tables::Row::Protocol::Struct as Protocol;
use crate::Tables::Skeleton::Protocol_Skeleton::Const as Protocol_Skeleton;
use crate::Tables::Value::Shape_Value::Fn as Shape_Value;

/// Renders `Configuration/Generated/Protocol.ts` through the TypeScript
/// machine.
pub(crate) fn Fn(Protocol:&Protocol) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type::Enum as Type, Value::Enum as Value};

	let ShapeEntries:Vec<Value> =
		Protocol.Shapes.iter().map(Shape_Value).collect();

	let MethodEntries:Vec<Value> = Protocol
		.Shapes
		.iter()
		.flat_map(|Shape| {
			Shape.Methods.iter().map(|Method| Method_Value(&Shape.Name, Method))
		})
		.collect();

	let Counts = Value::InlineObject(vec![
		(
			"dollarMethods".to_string(),
			Value::Number(Protocol.Counts.DollarMethods as f64),
		),
		(
			"proxyIdentifiers".to_string(),
			Value::Number(Protocol.Counts.ProxyIdentifiers as f64),
		),
		(
			"registerMethods".to_string(),
			Value::Number(Protocol.Counts.RegisterMethods as f64),
		),
		(
			"shapeMethods".to_string(),
			Value::Number(Protocol.Counts.ShapeMethods as f64),
		),
		(
			"shapeNames".to_string(),
			Value::Number(Protocol.Counts.ShapeNames as f64),
		),
		("shapes".to_string(), Value::Number(Protocol.Counts.Shapes as f64)),
	]);

	let Shapes = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(ShapeEntries)))),
		Type::ReadonlyArray(Box::new(Type::Named(
			"ProtocolShapeRow".to_string(),
		))),
	);

	let Methods = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(MethodEntries)))),
		Type::ReadonlyArray(Box::new(Type::Named(
			"ProtocolMethodRow".to_string(),
		))),
	);

	let Patches:[(String, Value); 3] = [
		("PROTOCOL_SHAPES".to_string(), Shapes),
		("PROTOCOL_METHODS".to_string(), Methods),
		("PROTOCOL_COUNTS".to_string(), Value::AsConst(Box::new(Counts))),
	];

	Machine::Entry::Run::Fn(Protocol_Skeleton, &Patches)
		.map_err(|Error| format!("Protocol.ts:{}", Error))
}
