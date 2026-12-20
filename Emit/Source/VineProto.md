```proto
// # Vine::Generated::Water: generated gRPC proto service/method entries
//
// ## Contract
//
// - `service ExtHostRPC`: one generated shape-level RPC method per resolved
//   `ExtHostRPC/<Shape>` surface, named with the exact VS Code shape name
//   (`Shape` segment after `ExtHostRPC/`); per-method `<Shape>__<method>` RPCs
//   are pruned now that the generated `MainContext` table covers every method.
// - Shapes are sorted; explicit `ExtHostRPC/<Shape>/$method` rows contribute
//   only to the shape-level RPC.
// - `MUST NOT` be edited by hand: Water writes this file; the next `Water Emit`
//   overwrites it (mechanism: generated output).
//
// ## Limits
//
// - Covers only `ExtHostRPC/*` surfaces present in the resolved surface rows;
//   source-derived methods are added only for shapes with a resolved row.
// - Generic `RPCRequest`/`RPCResponse` envelopes carry the surface payload;
//   message fields are not shape-specific yet.
//
// Schema index: this file declares the generated Vine gRPC proto entries.
```
