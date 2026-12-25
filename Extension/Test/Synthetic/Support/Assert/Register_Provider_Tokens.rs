//! # LibraryExtension::Test::Synthetic::Support::Assert::Register_Provider_Tokens: Register_Provider_Tokens

//! ## Contract
//!
//! - Leaf `Support::Assert::Register_Provider_Tokens` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Extracts every `register...Provider` identifier token from text.
pub fn Fn(Text:&str) -> BBTreeSet<String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let mut Current = String::new();

	for Character in Text.chars() {
		if Character.is_ascii_alphanumeric() || Character == '_' {
			Current.push(Character);
		} else {
			if Current.starts_with("register") && Current.ends_with("Provider")
			{
				Out.insert(Current.clone());
			}

			Current.clear();
		}
	}

	if Current.starts_with("register") && Current.ends_with("Provider") {
		Out.insert(Current);
	}

	Out
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
