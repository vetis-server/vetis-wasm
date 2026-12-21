# vetis-wasm

[![Crates.io downloads](https://img.shields.io/crates/d/vetis-wasm)](https://crates.io/crates/vetis-wasm) [![crates.io](https://img.shields.io/crates/v/vetis-wasm?style=flat-square)](https://crates.io/crates/vetis-wasm) [![Build Status](https://github.com/vetis-server/vetis-wasm/actions/workflows/rust.yml/badge.svg?event=push)](https://github.com/vetis-server/vetis-wasm/actions/workflows/rust.yml) ![Crates.io MSRV](https://img.shields.io/crates/msrv/vetis-wasm) [![Documentation](https://docs.rs/vetis-wasm/badge.svg)](https://docs.rs/vetis-wasm/latest/vetis-wasm) [![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/vetis-server/vetis-wasm/blob/main/LICENSE.md)  [![codecov](https://codecov.io/gh/vetis-server/vetis-wasm/graph/badge.svg?token=T0HSBAPVSI)](https://codecov.io/gh/vetis-server/vetis-wasm)

vetis-wasm adds webassembly support to your vetis server!

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
vetis-wasm = "0.1.0"
```

## Using API

```rust,ignore
WebSocketHook::builder()
  .matcher(PathMatcher::new(
      PathMatcherConfig::builder()
          .add_path("/ws*")
          .build()?,
  ))
  .sub_proto(WebSocketProto::default())
  .factory(ChatClientFactory::default())
  .build()?;
```

## vetis.yaml

There's no plans to provide this kind of configuration method.

### Configuration Options

- **matcher**: If set, this hook will be only called if request meet the criteria defined by him, otherwise, all requests will call this hook (optional)
- **subproto**: Specify which subproto to use, defaults to websocket default subprotocol
- **factory**: Allow provide websocket client factory type which implements WebsocketClientFactory trait

### Feature Flags

Choose the appropriate runtime feature for your project:

- `runtime-tokio` (default): Use with Tokio runtime

## License

Licensed under either of

- Apache License, Version 2.0
  (LICENSE-APACHE or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license
  (LICENSE-MIT or <https://opensource.org/licenses/MIT>)

at your option.

## Author

Rogerio Pereira Araujo <rogerio.araujo@gmail.com>
