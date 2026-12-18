# vetis-wasm

[![Crates.io downloads](https://img.shields.io/crates/d/vetis-wasm)](https://crates.io/crates/vetis-wasm) [![crates.io](https://img.shields.io/crates/v/vetis-wasm?style=flat-square)](https://crates.io/crates/vetis-wasm) [![Build Status](https://github.com/vetis-server/vetis-wasm/actions/workflows/rust.yml/badge.svg?event=push)](https://github.com/vetis-server/vetis-wasm/actions/workflows/rust.yml)

`vetis-wasm` runs WASI 0.3 command components as Vetis content hooks. Each matching request is sent to the component as JSON on its WASI stdin stream; the component writes one JSON response to stdout.

## Hook configuration

```rust,ignore
WasmHookConfig::builder()
  .module("examples/wasm-client/target/wasm32-wasip3/debug/wasm-client.wasm")
  .build()?;
```

The component receives a JSON object containing Vetis request metadata (`method`, `uri`, `path`, `query`, `scheme`, `host`, `version`, `headers`, and optional client/root information). Its stdout must contain a JSON object with `status` and optional `headers` and `body`, for example:

```json
{"status":200,"headers":{"content-type":"text/plain; charset=utf-8"},"body":"Hello from WASI 0.3"}
```

The host runs the component's `wasi:cli/run` export with WASI 0.3 stream imports. Filesystem and socket access are not granted by default. Component stdout is capped at 1 MiB.

Wasmtime's WASI 0.3 implementation is experimental and may change.

## Example client

Build the example component with a Rust toolchain that supports the `wasm32-wasip3` target, then configure the hook with its `.wasm` output:

```sh
rustup target add wasm32-wasip3
cargo build --manifest-path examples/wasm-client/Cargo.toml --target wasm32-wasip3
```

The client uses standard input/output, which the WASI 0.3 command world exposes as asynchronous streams.
