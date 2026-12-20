```proto
// # Vine::Generated::Water: generated gRPC proto service/method entries
//
// ## Contract
//
// - `service ExtHostRPC`: one generated shape-level RPC method per resolved
//   `ExtHostRPC/<Shape>` surface, named with the exact VS Code shape name
//   (`Shape` segment after `ExtHostRPC/`), plus one generated per-method RPC
//   per exact `$method` named `<Shape>__<method-without-$>`.
// - Shape methods come from explicit `ExtHostRPC/<Shape>/$method` rows and
//   from each shape's `$` methods in `extHost.protocol.ts` (parsed via
//   `Schema::Schema::Inventory::Parse::Protocol` when the source is found
//   under an ancestor of Vine); methods are sorted per shape, shapes sorted.
// - A shape with no `$` methods keeps only its shape-level RPC method.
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
