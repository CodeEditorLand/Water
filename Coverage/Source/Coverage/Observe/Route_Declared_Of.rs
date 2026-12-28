//! # Coverage::Coverage::Observe::Route_Declared_Of: route-declared candidates
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Model, Dictionary) -> BBTreeSet<String>`: candidate surfaces
//!   from the dictionary plus schema namespace methods and exported API
//!   functions, keyed by their exact `VSCodeAPI/<ns>/<name>` path; also
//!   `Protocol.json` canonical RPC shapes (`shapeNames` union `proxyOrder`,
//!   falling back to `shapeSignatures`/`shapeMethods` keys for older ledgers)
//!   as `ExtHostRPC/<Shape>`.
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
			// Canonical RPC surfaces are the plain `shapeNames` plus the
			// `MainContext` `proxyOrder` proxies. Rich `shapeSignatures` also
			// lists non-proxy digit-suffixed ExtHost interfaces, so use it (or
			// `shapeMethods`) only as a fallback for older ledgers.
			let mut Shapes:BBTreeSet<String> = BBTreeSet::new();

			let mut Canonical = false;

			for Key in ["shapeNames", "proxyOrder"] {
				if let Some(Items) =
					Value.get(Key).and_then(|Item| Item.as_array())

				{
					Canonical = true;

					for Item in Items {
						if let Some(Name) =
							Item.as_str().filter(|Name| !Name.trim().is_empty())

						{
							Shapes.insert(Name.to_string());
						}
					}
				}
			}

			if !Canonical {
				if let Some(Map) = Value
					.get("shapeSignatures")
					.and_then(|Item| Item.as_object())
					.or_else(|| {
						Value
							.get("shapeMethods")
							.and_then(|Item| Item.as_object())
					}) {
					for Shape in Map.keys() {
						if !Shape.trim().is_empty() {
							Shapes.insert(Shape.clone());
						}
					}
				}
			}

			for Shape in Shapes.iter() {
				Insert::Fn(&mut Out, &format!("ExtHostRPC/{Shape}"));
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
