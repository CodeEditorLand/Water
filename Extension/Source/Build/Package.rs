//! # LibraryExtension::Build::Package: base extension package writer
//!
//! ## Contract
//!
//! - `Copy_Table::Fn(WaterDir, Out)`: copies the shared `SurfaceTable.json` and
//!   `SurfaceTable.ts` beside `extension.js` when present.
//! - `Copy_UI::Fn(WaterDir, Out)`: copies `WaterDir/UI.json` to
//!   `Out/UIScenarios.json` when present.
//! - `Build_Base::Fn(WaterDir, Policy, Out)`: shared base package writer:
//!   dictionary copy, Rest-compiled `extension.js`, generated `FuzzSkip.json`,
//!   and `package.json`.

pub mod Build_Base;

pub mod Copy_Table;

pub mod Copy_UI;
