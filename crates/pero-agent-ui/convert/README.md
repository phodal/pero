# affect-convert

Convert a captured compiled React preview to JSON, then open the JSON in a native GPUI window. The converter uses the same path for every preview.

## Run

Run these commands from the Pero repository root.

```sh
cargo run --manifest-path crates/pero-agent-ui/convert/Cargo.toml -- \
  --root tmp/affectui-agents/components/approval-card
cargo run --manifest-path crates/pero-agent-ui/convert/Cargo.toml -- --all
cargo run --manifest-path crates/pero-agent-ui/convert/Cargo.toml -- \
  --snapshot crates/pero-agent-ui/convert/out/approval-card.ir.json --look clean
cargo run --manifest-path crates/pero-agent-ui/convert/Cargo.toml --features gpui-preview -- \
  --preview crates/pero-agent-ui/convert/out/approval-card.ir.json --look default
cargo test --manifest-path crates/pero-agent-ui/convert/Cargo.toml --features gpui-preview
```

A single conversion takes a preview directory containing `clean/`, `default/`, or both and writes `<slug>.ir.json`. Batch conversion takes the directory of previews. The captured components directory is the default batch input and `out/` is the default output directory. Use `--out` to select a destination.

## IR and native preview

The `structure` section describes source elements, ordered children and props, event expressions, CSS rules, and keyframe declarations. Element IDs identify source byte offsets within a module. Candidate style references are useful during static inspection.

The `program` section contains the compiled modules used to build the native scene. The preview chooses a default export for the selected look, preferring the demo entry over libraries that it imports. It resolves captured relative modules, including exports from the shared capture assets, inside the in-memory JavaScript host. `--snapshot` prints the resolved tree and runtime diagnostics. It includes computed CSS when built with `gpui-preview`.

The native window resolves component instances and state, applies both component and separately captured preview styles, and binds supported pointer, keyboard, focus, and text-input events to their handlers. The renderer supports common flex and grid layouts with mixed column sizes, intrinsic tooltip width, absolute and percentage placement, CSS inheritance and variables, SVG geometry, and CSS transitions and keyframes. Frame callbacks use the native window clock. Transitions track each property independently, including color, opacity, and two-dimensional translation. Layout bounds are sent back to the preview host so that measured geometry and resize observations can affect the next frame.

The host covers the compiled React primitives and browser APIs used by these local previews. Browser-only APIs, full CSS layout and effects, embedded content, and production agent integrations remain separate. Local demo actions exercise the captured state and timers.
