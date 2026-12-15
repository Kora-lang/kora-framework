//! Security (Malformed JSON-RPC, Identifier-Boundary Rename) & Performance Tests for `kora-lsp`.

use kora_lsp::{DapSession, LanguageServer, discover_kora_tests, rename_symbol_in_document};
use std::time::Instant;

#[test]
fn security_handles_malformed_jsonrpc_and_prevents_partial_identifier_corruption() {
    // Malformed JSON must return None cleanly without panicking
    assert!(LanguageServer::handle_message("{not valid json").is_none());
    assert!(
        LanguageServer::handle_message("{\"jsonrpc\":\"2.0\",\"method\":\"unknown\"}").is_none()
    );

    // Rename must respect word boundaries (never corrupt `userId` when renaming `id`)
    let src = "let id = 1\nlet userId = id + 2\nlet identity = userId\n";
    let edit = rename_symbol_in_document("file:///a.kora", src, "id", "record_id");
    let edits = edit["changes"]["file:///a.kora"].as_array().unwrap();
    assert_eq!(edits.len(), 2, "must only rename exact `id` tokens");

    // DAP unknown command returns structured success=false rather than panicking
    let mut dap = DapSession::new();
    let bad = dap.handle_request(&serde_json::json!({ "seq": 1, "command": "evilExec" }));
    assert_eq!(bad["success"], false);
}

#[test]
fn perf_lsp_didopen_completion_rename_and_test_discovery_throughput() {
    let mut src = String::new();
    for i in 0..200 {
        src.push_str(&format!(
            "fn test_case_{i}() {{ let val = {i}\n println(val) }}\n"
        ));
    }

    let t0 = Instant::now();
    let open_msg = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didOpen",
        "params": {
            "textDocument": { "uri": "file:///perf.kora", "text": src }
        }
    })
    .to_string();
    let _ = LanguageServer::handle_message(&open_msg);

    let rename_msg = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 9,
        "method": "textDocument/rename",
        "params": {
            "textDocument": { "uri": "file:///perf.kora" },
            "position": { "line": 0, "character": 24 },
            "newName": "value"
        }
    })
    .to_string();
    let resp = LanguageServer::handle_message(&rename_msg).unwrap();
    assert!(resp.contains("value"));

    let discovered = discover_kora_tests(&src);
    assert_eq!(discovered.len(), 200);
    assert!(
        t0.elapsed().as_millis() < 2000,
        "LSP round-trip regression: {:?}",
        t0.elapsed()
    );
}
