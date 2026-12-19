# WaterEmit

`WaterEmit::Emit` reads `<WaterDir>/maps/Mountain.json` and emits Mountain's
`Configuration/Generated/` tree. Every emitted surface is gated against the
exact VS Code surfaces in `<WaterDir>/dictionary.json` before anything is
written.

## Emitted contract

- `Configuration/Generated/Contract.rs` - the generic contract:

  ```rust
  pub trait Surface {
      const TILE:&'static str;
      const SURFACE:&'static str;
      fn Handle(&self, Args:&str) -> Result<String, String>;
  }

  pub struct Registry;

  impl Registry {
      pub const TABLE:&'static [(&'static str, &'static str, &'static str)];
      pub fn Handle(Surface:&str, Args:&str) -> Result<String, String>;
  }
  ```

  `Registry::TABLE` is the generated `(tile, surface, match)` table and
  `Registry::Handle` dispatches to the generated `Default` impl for that
  surface (`Err("Unknown_Surface:<name>")` otherwise).

- `Configuration/Generated/<surface>.rs` - a thin default impl:

  ```rust
  use super::Contract::Surface;

  pub const TILE:&str = "Mountain/<surface>";
  pub const SURFACE:&str = "<surface>";
  pub const MATCH:&str = "exact";

  pub struct Default;

  impl Surface for Default {
      const TILE:&'static str = self::TILE;
      const SURFACE:&'static str = self::SURFACE;

      fn Handle(&self, Args:&str) -> Result<String, String> {
          Err(format!("Passthrough:{}", self::SURFACE))
      }
  }
  ```

- `Configuration/Generated/Module.rs` - `#[path]` index, including
  `pub mod Contract;` plus one module per surface.
- `Configuration/Generated/Matrix.rs` - tile table `(tile, surface, match)`.

## Authored overrides

`<WaterDir>/Override/Water/**` is copied into `Configuration/Override/` and
wins over Generated. When the override tree exists, the emitter writes
`Override/Water/README.md` (if absent) with an example override implementing
the same `Contract::Surface` trait:

```rust
use crate::Generated::Contract::Surface;

pub const TILE:&str = "Mountain/VSCodeAPI/languages/registerHoverProvider";
pub const SURFACE:&str = "VSCodeAPI/languages/registerHoverProvider";
pub const MATCH:&str = "exact";

pub struct Override;

impl Surface for Override {
    const TILE:&'static str = self::TILE;
    const SURFACE:&'static str = self::SURFACE;

    fn Handle(&self, Args:&str) -> Result<String, String> {
        Ok(Args.to_string())
    }
}
```
