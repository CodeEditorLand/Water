//! # Environment::Environment::Tests: environment provisioning checks
//!
//! ## Contract
//!
//! - Checks `Role_Unknown` and `Package_Missing` refusals, the `extension`
//!   manifest fields and absence of `tsconfig.json`, the generated
//!   `development` tsconfig and `Stubs.d.ts` contents, and that an up-to-date
//!   environment skips pnpm and preserves files.
//!
//! ## Limits
//!
//! - Exercises the offline paths only; a real pnpm install is not run.

mod Counter;

mod Development_Tsconfig_Contract;

mod Extension_Manifest_Records_Roles_And_Roots;

mod Package_Missing;

mod Role_Unknown;

mod Scratch;

mod Up_To_Date_Production_Skips_Pnpm_And_Preserves_Files;
