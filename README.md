# Wgpu Hello World Example, but no_std

Demonstrates using Winit and Wgpu on wasm32v1-none, a no_std target.

## Running the Demo

`wasm-pack` doesn't seem to support overriding the target to `wasm32v1-none`,
so you must build and generate bindings manually:

```bash
cargo build --release --target wasm32v1-none
wasm-bindgen target/wasm32v1-none/release/wasm32v1-none-wgpu.wasm --target web --out-dir pkg --no-typescript
```

This can then be served using something like `miniserve`:

```bash
miniserve . --index "index.html" -p 8080
```

If you're on a native platform, `cargo run` should also work just fine, but that's
not as interesting!
