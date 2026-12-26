//! # Coverage::Coverage::Observe::Route_Declared_Of: route-declared candidates
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Model, Dictionary) -> BBTreeSet<String>`: candidate surfaces
//!   from the dictionary plus schema namespace methods and exported API
//!   functions, keyed by their exact `VSCodeAPI/<ns>/<name>` path; also
//!   `Protocol.json` shapes (`shapeSignatures`, falling back to `shapeMethods`
//!   keys) as `ExtHostRPC/<Shape>`.
//!
//! ## Limits
//!
//! - A missing or malformed `Protocol.json` is ignored.

/// Candidate surfaces from the dictionary plus schema namespace methods and
/// exported API functions, keyed by their exact `VSCodeAPI/<ns>/<name>` path.
pub(crate) fn Fn(
	WaterDir:&Path,

	Model:&Model,

	Dictionary:&BBTreeSet<String>,
) -> BBTreeSet<String> {

	let mut Out = Dictionary.clone();

	let Protocol_Path = WaterDir.join("Protocol.json");

	if let Ok(Text) = Hosted::File::Read::Fn(&Protocol_Path) {
		if let Ok(Value) = Hosted::JSON::Parse::Fn(&Text) {
			// `shapeSignatures` covers every `*Shape` interface (including
			// digit-suffixed shapes); `shapeMethods` is the fallback when a
			// producer writes only the exact `$` method lists.
			let Shapes = Value
				.get("shapeSignatures")
				.and_then(|Item| Item.as_object())
				.or_else(|| {
					Value.get("shapeMethods").and_then(|Item| Item.as_object())
				});

			if let Some(Shapes) = Shapes {
				for Shape in Shapes.keys() {
					Insert::Fn(&mut Out, &format!("ExtHostRPC/{Shape}"));
				}
			}
		}
	}

	for Method in Model.Methods.iter() {
		if Method.Namespace.is_empty() || Method.Name.is_empty() {
			continue;
		}

		Insert::Fn(
			&mut Out,

			&format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name),
		);
	}

	for API in Model.API.iter() {
		if API.Namespace.is_empty() || API.Name.is_empty() {
			continue;
		}

		Insert::Fn(
			&mut Out,

			&format!("VSCodeAPI/{}/{}", API.Namespace, API.Name),
		);
	}

	Out
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Coverage::Support::Insert;
