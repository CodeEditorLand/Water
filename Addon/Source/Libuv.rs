//! # Addon::Libuv: bounded libuv handle snapshot and native hook exports
//!
//! ## Contract
//!
//! - `Collect() -> Snapshot`: resolves the host's libuv symbols
//!   (`uv_default_loop`, `uv_walk`, `uv_handle_get_type`,
//!   `uv_handle_type_name`, `uv_is_closing`, `uv_loop_alive`, `uv_now`) with
//!   `dlopen(NULL)`/`dlsym` on Unix, walks the default loop and returns up to
//!   `MAX_HANDLES` (64) handle type names (closing handles suffixed
//!   `:closing`), whether the loop is alive and `uv_now`; off Unix the symbols
//!   are unavailable and the snapshot degrades accordingly.
//! - `Fn() -> napi::Result<Vec<String>>` (`uv_handles`): returns the collected
//!   handle names, or an empty array when libuv symbols are unavailable.
//! - `Snapshot() -> napi::Result<u32>` (`uv_snapshot`): records one
//!   `Libuv/handles` row through `Native::Record` when armed and returns the
//!   number of handles; unavailable libuv records `unavailable` in the args.
//! - `MUST` degrade to an unavailable snapshot when any libuv symbol is missing
//!   (mechanism: `Option` from `Resolve`).
//! - Refuses a ring push, live or durable append failure as a typed napi error
//!   (mechanism: `napi::Result` via `map_err`).
//!
//! ## Limits
//!
//! - Read-only inspection: it does not interpose `uv_fs_*`/`uv_spawn` calls;
//!   operation recording below JS needs the optional `Patch/Native.patch` Node
//!   rebuild (`WaterNativeRecord`).
//! - Walks at most 64 handles and does not open, close or ref any handle.
//! - Symbol lookup happens once per process through `OnceLock`; a process that
//!   loads libuv after the first failed lookup stays unavailable.

use std::{
	ffi::{CStr, CString, c_char, c_int, c_void},
	sync::OnceLock,
};

use bbtree::unsync::BBTreeMap;

use napi_derive::napi;

/// Maximum handles collected per snapshot.
const MAX_HANDLES:usize = 64;

/// `RTLD_NOW` value shared by macOS and Linux.
#[cfg(unix)]
const RTLD_NOW:c_int = 2;

#[cfg(unix)]
unsafe extern "C" {

	/// Opens the main program handle when `Filename` is null.
	fn dlopen(Filename:*const c_char, Flags:c_int) -> *mut c_void;

	/// Resolves `Symbol` in `Handle`.
	fn dlsym(Handle:*mut c_void, Symbol:*const c_char) -> *mut c_void;
}

type DefaultLoopFn = unsafe extern "C" fn() -> *mut c_void;

type WalkFn = unsafe extern "C" fn(
	*mut c_void,
	Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,

	*mut c_void,
) -> c_int;

type GetTypeFn = unsafe extern "C" fn(*mut c_void) -> c_int;

type TypeNameFn = unsafe extern "C" fn(c_int) -> *const c_char;

type IsClosingFn = unsafe extern "C" fn(*mut c_void) -> c_int;

type LoopAliveFn = unsafe extern "C" fn(*mut c_void) -> c_int;

type LoopNowFn = unsafe extern "C" fn(*mut c_void) -> u64;

/// Resolved libuv function table.
#[derive(Clone, Copy)]
struct Symbols {

	DefaultLoop:DefaultLoopFn,

	Walk:WalkFn,

	GetType:GetTypeFn,

	TypeName:TypeNameFn,

	IsClosing:IsClosingFn,

	LoopAlive:LoopAliveFn,

	LoopNow:LoopNowFn,
}

/// One collected libuv loop snapshot.
pub struct Snapshot {

	/// True when libuv symbols resolved and the loop was walked.
	pub Available:bool,

	/// Collected handle type names (at most `MAX_HANDLES`).
	pub Handles:Vec<String>,

	/// True when `uv_loop_alive` reported pending work.
	pub Alive:bool,

	/// Loop time in milliseconds from `uv_now`.
	pub Now:u64,
}

/// State shared with the `uv_walk` callback.
struct WalkState {

	Symbols:Symbols,

	Handles:Vec<String>,
}

/// Resolves one symbol from `Handle` as a `T` function pointer.
#[cfg(unix)]
unsafe fn Symbol<T>(Handle:*mut c_void, Name:&str) -> Option<T> {

	let Name = CString::new(Name).ok()?;

	let Pointer = unsafe { dlsym(Handle, Name.as_ptr()) };

	if Pointer.is_null() {
		return None;
	}

	Some(unsafe { std::mem::transmute_copy::<*mut c_void, T>(&Pointer) })
}

/// Resolves the libuv symbol table once per process.
fn Resolve() -> Option<Symbols> {

	static Resolved:OnceLock<Option<Symbols>> = OnceLock::new();

	*Resolved.get_or_init(|| {
		#[cfg(unix)]
		{
			let Handle = unsafe { dlopen(std::ptr::null(), RTLD_NOW) };

			if Handle.is_null() {
				return None;
			}

			Some(Symbols {
				DefaultLoop:unsafe { Symbol(Handle, "uv_default_loop") }?,

				Walk:unsafe { Symbol(Handle, "uv_walk") }?,

				GetType:unsafe { Symbol(Handle, "uv_handle_get_type") }?,

				TypeName:unsafe { Symbol(Handle, "uv_handle_type_name") }?,

				IsClosing:unsafe { Symbol(Handle, "uv_is_closing") }?,

				LoopAlive:unsafe { Symbol(Handle, "uv_loop_alive") }?,

				LoopNow:unsafe { Symbol(Handle, "uv_now") }?,
			})
		}

		#[cfg(not(unix))]
		{
			None
		}
	})
}

/// `uv_walk` callback: appends one handle type name, bounded by `MAX_HANDLES`.
unsafe extern "C" fn Walk(Handle:*mut c_void, Arg:*mut c_void) {

	if Handle.is_null() || Arg.is_null() {
		return;
	}

	let State = unsafe { &mut *(Arg as *mut WalkState) };

	if State.Handles.len() >= MAX_HANDLES {
		return;
	}

	let Type = unsafe { (State.Symbols.GetType)(Handle) };

	let Name = unsafe { (State.Symbols.TypeName)(Type) };

	let Text = if Name.is_null() {
		"unknown".to_string()
	} else {
		unsafe { CStr::from_ptr(Name) }.to_string_lossy().to_string()
	};

	let Closing = unsafe { (State.Symbols.IsClosing)(Handle) } != 0;

	State.Handles.push(if Closing {
		format!("{}:closing", Text)
	} else {
		Text
	});
}

/// Collects a bounded snapshot of the default libuv loop.
pub fn Collect() -> Snapshot {

	let Some(Symbols) = Resolve() else {
		return Snapshot {
			Available:false,

			Handles:Vec::new(),

			Alive:false,

			Now:0,
		};
	};

	let Loop = unsafe { (Symbols.DefaultLoop)() };

	if Loop.is_null() {
		return Snapshot {
			Available:false,

			Handles:Vec::new(),

			Alive:false,

			Now:0,
		};
	}

	let mut State = WalkState { Symbols, Handles:Vec::new() };

	unsafe {
		(Symbols.Walk)(
			Loop,

			Some(Walk),

			&mut State as *mut WalkState as *mut c_void,
		)
	};

	let Alive = unsafe { (Symbols.LoopAlive)(Loop) } != 0;

	let Now = unsafe { (Symbols.LoopNow)(Loop) };

	Snapshot { Available:true, Handles:State.Handles, Alive, Now }
}

/// Formats handle names as sorted `name=count` pairs joined by commas.
pub fn Format(Handles:&[String]) -> String {

	let mut Counts:BBTreeMap<&str, usize> = BBTreeMap::new();

	for Name in Handles {
		*Counts.entry(Name.as_str()).or_insert(0) += 1;
	}

	Counts
		.into_iter()
		.map(|(Name, Count)| format!("{}={}", Name, Count))
		.collect::<Vec<String>>()
		.join(",")
}

/// Returns the collected handle names, or an empty array when unavailable.
#[napi(js_name = "uv_handles")]
pub fn Fn() -> napi::Result<Vec<String>> { Ok(Collect().Handles) }

/// Records one `Libuv/handles` row when armed and returns the handle count.
#[napi(js_name = "uv_snapshot")]
pub fn Snapshot_Fn() -> napi::Result<u32> {

	let Current = Collect();

	let Count = Current.Handles.len() as u32;

	let Args = if Current.Available {
		Format(&Current.Handles)
	} else {
		"unavailable".to_string()
	};

	crate::Native::Record(
		"Libuv/handles",

		&Args,

		&(if Current.Available {
			format!("alive={},now={}", i32::from(Current.Alive), Current.Now)
		} else {
			String::new()
		}),

		false,
	)
	.map_err(napi::Error::from_reason)?;

	Ok(Count)
}

#[cfg(test)]
mod Tests {
	/// Formatting sorts names and counts duplicates.
	#[test]
	fn Format_Counts_And_Sorts_Handles() {
		assert_eq!(
			super::Format(&vec![
				"pipe".to_string(),

				"tcp".to_string(),

				"pipe".to_string()
			]),

			"pipe=2,tcp=1"
		);
	}

	/// An empty list formats as the empty string.
	#[test]
	fn Format_Empty_Is_Empty() {
		assert_eq!(super::Format(&[]), "");
	}

	/// Collecting outside a Node host degrades to an unavailable snapshot.
	#[test]
	fn Collect_Without_Node_Is_Unavailable_And_Empty() {
		let Current = super::Collect();

		assert!(!Current.Available);

		assert!(Current.Handles.is_empty());

		assert_eq!(Current.Now, 0);
	}

	/// Recording a snapshot while unarmed is a no-op that returns the count.
	#[test]
	fn Snapshot_When_Unarmed_Returns_Count() {
		Events::Armed::Set(false);

		assert_eq!(super::Snapshot_Fn().expect("snapshot"), 0);
	}
}
