#[test]
fn wasm_config_requires_a_component_path() {
    let error = crate::WasmHookConfig::builder()
        .build()
        .expect_err("missing component path must be rejected");

    assert!(error.to_string().contains("component path"));
}

#[test]
fn wasm_response_is_converted_to_vetis_response() {
    let response = super::tokio::response_from_wasm(
        br#"{"status":201,"headers":{"content-type":"text/plain"},"body":"created"}"#,
    )
    .expect("valid WASM response");

    assert_eq!(response.status(), http::StatusCode::CREATED);
    assert_eq!(response.headers()["content-type"], "text/plain");
}

#[test]
fn wasm_response_rejects_invalid_status_codes() {
    let error = super::tokio::response_from_wasm(br#"{"status":99}"#)
        .err()
        .expect("invalid status must be rejected");

    assert!(error.to_string().contains("Invalid status"));
}
