use crate::WasmHookConfig;
use cel::Context;
use http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use serde::Deserialize;
use std::{collections::BTreeMap, path::PathBuf};
use vetis::{
    Request, Response, VetisFutureResult, VetisResult,
    errors::VetisError,
    hook::{Hook, HookConfig as _, HookPhase},
    matcher::Matcher,
};
use wasmtime::{
    Config, Engine, Store,
    component::{Component, Linker, ResourceTable},
};
use wasmtime_wasi::{
    WasiCtx, WasiCtxView, WasiView,
    p2::pipe::{MemoryInputPipe, MemoryOutputPipe},
    p3::bindings::Command,
};

const MAX_WASM_RESPONSE_BYTES: usize = 1024 * 1024;

/// A Vetis hook that runs a WASI 0.3 component for each matching request.
pub struct WasmHook {
    module: PathBuf,
    matcher: Option<Box<dyn Matcher>>,
    runtime: Option<WasmRuntime>,
}

unsafe impl Send for WasmHook {}
unsafe impl Sync for WasmHook {}

struct WasmRuntime {
    engine: Engine,
    component: Component,
    linker: Linker<WasmState>,
}

struct WasmState {
    wasi: WasiCtx,
    table: ResourceTable,
}

impl WasiView for WasmState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

#[derive(Deserialize)]
struct WasmResponse {
    status: u16,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default)]
    body: String,
}

pub(super) fn response_from_wasm(output: &[u8]) -> VetisResult<Response> {
    let wasm_response: WasmResponse = serde_json::from_slice(output).map_err(|error| {
        VetisError::hook(format!(
            "Invalid JSON response from WASM component: {error}"
        ))
    })?;
    let status = StatusCode::from_u16(wasm_response.status).map_err(|error| {
        VetisError::hook(format!("Invalid status from WASM component: {error}"))
    })?;
    let mut headers = HeaderMap::new();
    for (name, value) in wasm_response.headers {
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|error| {
            VetisError::hook(format!("Invalid response header name from WASM: {error}"))
        })?;
        let value = HeaderValue::from_str(&value).map_err(|error| {
            VetisError::hook(format!("Invalid response header value from WASM: {error}"))
        })?;
        headers.append(name, value);
    }

    Ok(Response::builder()
        .status(status)
        .headers(headers)
        .text(&wasm_response.body))
}

impl WasmHook {
    /// Create a new WASI component hook with the provided configuration.
    pub fn new(config: WasmHookConfig) -> Self {
        let module = PathBuf::from(config.module());
        let matcher = config
            .matcher()
            .map(|matcher_config| matcher_config.boxed_matcher());

        Self {
            module,
            matcher,
            runtime: None,
        }
    }

    async fn execute(&self, input: Vec<u8>) -> VetisResult<Vec<u8>> {
        let runtime = self
            .runtime
            .as_ref()
            .ok_or_else(|| VetisError::hook("WASM hook has not been initialized"))?;
        let stdout = MemoryOutputPipe::new(MAX_WASM_RESPONSE_BYTES);
        let mut wasi_builder = WasiCtx::builder();
        wasi_builder
            .stdin(MemoryInputPipe::new(input))
            .stdout(stdout.clone());
        let wasi = wasi_builder.build();
        let state = WasmState {
            wasi,
            table: ResourceTable::default(),
        };
        let mut store = Store::new(&runtime.engine, state);
        let command = Command::instantiate_async(&mut store, &runtime.component, &runtime.linker)
            .await
            .map_err(|error| {
                VetisError::hook(format!("Failed to instantiate WASM component: {error}"))
            })?;
        let result = store
            .run_concurrent(async move |store| command.wasi_cli_run().call_run(store).await)
            .await
            .map_err(|error| VetisError::hook(format!("WASM component execution failed: {error}")))?
            .map_err(|error| {
                VetisError::hook(format!("WASM component execution failed: {error}"))
            })?;
        if result.is_err() {
            return Err(VetisError::hook("WASM component returned a failure status"));
        }

        Ok(stdout.contents().to_vec())
    }
}

impl Hook for WasmHook {
    fn init<'a>(&'a mut self) -> VetisFutureResult<'a, ()> {
        Box::pin(async move {
            let mut config = Config::new();
            config.wasm_component_model_async(true);
            let engine = Engine::new(&config).map_err(|error| {
                VetisError::hook(format!("Failed to create WASM engine: {error}"))
            })?;
            let component = Component::from_file(&engine, &self.module).map_err(|error| {
                VetisError::hook(format!(
                    "Failed to load WASM component {}: {error}",
                    self.module.display()
                ))
            })?;
            let mut linker = Linker::<WasmState>::new(&engine);
            wasmtime_wasi::p3::add_to_linker(&mut linker).map_err(|error| {
                VetisError::hook(format!("Failed to configure WASI 0.3 imports: {error}"))
            })?;
            self.runtime = Some(WasmRuntime {
                engine,
                component,
                linker,
            });
            Ok(())
        })
    }

    fn has_matches(&self, context: &Context) -> bool {
        self.matcher
            .as_ref()
            .is_none_or(|matcher| matcher.is_match(context))
    }

    fn phase(&self) -> HookPhase {
        HookPhase::Content
    }

    fn matcher_mut(&mut self) -> Option<&mut Box<dyn Matcher>> {
        self.matcher.as_mut()
    }

    fn handle<'a>(
        &'a self,
        request: Request,
        _response: Option<Response>,
    ) -> VetisFutureResult<'a, (Request, Option<Response>)> {
        Box::pin(async move {
            let input = serde_json::to_vec(&request.as_ref()).map_err(|error| {
                VetisError::hook(format!("Failed to serialize request for WASM: {error}"))
            })?;
            let output = self.execute(input).await?;
            let response = response_from_wasm(&output)?;
            Ok((request, Some(response)))
        })
    }
}
