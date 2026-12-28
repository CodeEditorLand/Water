//! # Addon::Probe::Libuv::Support::Record::Symbols: resolved libuv function table

/// Resolved libuv function table.
#[derive(Clone, Copy)]
pub(in crate::Probe::Libuv) struct Struct {

	pub(in crate::Probe::Libuv) DefaultLoop:Default_Loop_Fn::Type,

	pub(in crate::Probe::Libuv) Walk:Walk_Fn::Type,

	pub(in crate::Probe::Libuv) GetType:Get_Type_Fn::Type,

	pub(in crate::Probe::Libuv) TypeName:Type_Name_Fn::Type,

	pub(in crate::Probe::Libuv) IsClosing:Is_Closing_Fn::Type,

	pub(in crate::Probe::Libuv) LoopAlive:Loop_Alive_Fn::Type,

	pub(in crate::Probe::Libuv) LoopNow:Loop_Now_Fn::Type,
}

use super::super::Function::{
	Default_Loop_Fn,
	Get_Type_Fn,
	Is_Closing_Fn,
	Loop_Alive_Fn,
	Loop_Now_Fn,
	Type_Name_Fn,
	Walk_Fn,
};
