# affect-convert

Convert a captured compiled React preview to JSON, then inspect the resolved element tree. The converter uses the same path for every preview.

## Run

Run these commands from the Pero repository root.

```sh
cargo run --manifest-path crates/pero-agent-ui/convert/Cargo.toml -- \
  --root tmp/affectui-agents/components/approval-card
cargo run --manifest-path crates/pero-agent-ui/convert/Cargo.toml -- --all
cargo run --manifest-path crates/pero-agent-ui/convert/Cargo.toml -- \
  --snapshot crates/pero-agent-ui/convert/out/approval-card.ir.json --look clean
cargo test --manifest-path crates/pero-agent-ui/convert/Cargo.toml
```

A single conversion takes a preview directory containing `clean/`, `default/`, or both and writes `<slug>.ir.json`. Batch conversion takes the directory of previews. The captured components directory is the default batch input and `out/` is the default output directory. Use `--out` to select a destination.

## IR and element tree

The `structure` section describes source elements, ordered children and props, event expressions, CSS rules, and keyframe declarations. Element IDs identify source byte offsets within a module. Candidate style references are useful during static inspection.

The `program` section contains the compiled modules used to build the element tree. The preview chooses a default export for the selected look, preferring the demo entry over libraries that it imports. It resolves captured relative modules, including exports from the shared capture assets, inside the in-memory JavaScript host. `--snapshot` prints the resolved tree and runtime diagnostics.
