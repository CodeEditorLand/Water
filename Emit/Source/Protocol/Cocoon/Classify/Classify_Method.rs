//! # Emit::Cocoon::Classify::Classify_Method: Classifies one declared method: always `Relay`, with observation deciding only the evidence (`observed:...` when seen, e
//!
//! ## Contract
//!
//! - Leaf `Classify::Classify_Method` of `Emit::Cocoon`; the parent router contract applies.

/// Classifies one declared method: always `Relay`, with observation deciding
/// only the evidence (`observed:...` when seen, else `Rest:...`).
pub(crate) fn Fn(Key:&str, Observed:&BBTreeSet<String>) -> (String, String) {
	let Evidence = if Observed.contains(Key) {
		format!("observed:Harness/Events.json:{}", Key)
	} else {
		format!("Rest:extHost.protocol:{}", Key)
	};

	(DEFAULT_KIND.to_string(), Evidence)
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::Classify::Default_Kind::Const as DEFAULT_KIND;
