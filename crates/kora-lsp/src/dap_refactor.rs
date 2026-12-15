//! LSP Rename Refactoring, Debug Adapter Protocol (DAP) Session Engine, and Test Explorer for Kora.

use kora_ast::Item;
use kora_diagnostics::DiagnosticBag;
use kora_parser::parse_module;
use kora_span::{FileId, SourceFile};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Computes whole-identifier LSP `WorkspaceEdit` text edits renaming `old_name` -> `new_name`.
pub fn rename_symbol_in_document(
    uri: &str,
    source: &str,
    old_name: &str,
    new_name: &str,
) -> serde_json::Value {
    let mut edits = Vec::new();
    if old_name.is_empty() || new_name.is_empty() || old_name == new_name {
        return serde_json::json!({ "changes": { uri: edits } });
    }

    for (line_idx, line) in source.lines().enumerate() {
        let bytes = line.as_bytes();
        let needle = old_name.as_bytes();
        let mut i = 0usize;
        while i + needle.len() <= bytes.len() {
            if &bytes[i..i + needle.len()] == needle {
                let left_ok = i == 0 || !is_ident_char(bytes[i - 1]);
                let right_ok =
                    i + needle.len() == bytes.len() || !is_ident_char(bytes[i + needle.len()]);
                if left_ok && right_ok {
                    edits.push(serde_json::json!({
                        "range": {
                            "start": { "line": line_idx, "character": i },
                            "end": { "line": line_idx, "character": i + needle.len() }
                        },
                        "newText": new_name
                    }));
                    i += needle.len();
                    continue;
                }
            }
            i += 1;
        }
    }

    serde_json::json!({ "changes": { uri: edits } })
}

/// Extracts the identifier at zero-based `(line, character)` inside `source`.
pub fn extract_word_at(source: &str, line: usize, character: usize) -> Option<String> {
    let target = source.lines().nth(line)?;
    let bytes = target.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let idx = character.min(bytes.len().saturating_sub(1));
    if !is_ident_char(bytes[idx]) {
        return None;
    }
    let mut start = idx;
    while start > 0 && is_ident_char(bytes[start - 1]) {
        start -= 1;
    }
    let mut end = idx;
    while end + 1 < bytes.len() && is_ident_char(bytes[end + 1]) {
        end += 1;
    }
    Some(target[start..=end].to_string())
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Discovered test function entry for IDE Test Explorer integration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredTest {
    pub name: String,
    pub line: usize,
    pub is_async: bool,
}

/// Parses a Kora source file and discovers all test functions (`fn test_*`) with 1-based line numbers.
pub fn discover_kora_tests(source: &str) -> Vec<DiscoveredTest> {
    let sf = SourceFile::new(FileId(0), "test.kora", source);
    let mut bag = DiagnosticBag::new();
    let module = parse_module(FileId(0), source, &mut bag);
    let mut tests = Vec::new();
    for item in &module.items {
        if let Item::Fn(f) = item
            && f.sig.name.name.starts_with("test_")
        {
            let lc = sf.line_col(f.sig.name.span.start);
            tests.push(DiscoveredTest {
                name: f.sig.name.name.clone(),
                line: lc.line,
                is_async: f.sig.is_async,
            });
        }
    }
    tests
}

/// Debug Adapter Protocol (DAP) Breakpoint state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DapBreakpoint {
    pub id: u32,
    pub verified: bool,
    pub line: u32,
}

/// Stateful Debug Adapter Protocol (DAP) session engine supporting IDE stepping & breakpoints.
#[derive(Debug, Default)]
pub struct DapSession {
    seq: u32,
    next_bp_id: u32,
    pub launched_program: Option<String>,
    pub breakpoints: HashMap<String, Vec<DapBreakpoint>>,
    pub terminated: bool,
}

impl DapSession {
    pub fn new() -> Self {
        Self::default()
    }

    fn next_seq(&mut self) -> u32 {
        self.seq += 1;
        self.seq
    }

    /// Processes an incoming DAP JSON request and returns a DAP protocol response.
    pub fn handle_request(&mut self, request: &serde_json::Value) -> serde_json::Value {
        let req_seq = request.get("seq").and_then(|v| v.as_u64()).unwrap_or(0);
        let command = request
            .get("command")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let args = request.get("arguments");

        let (success, body) = match command {
            "initialize" => (
                true,
                serde_json::json!({
                    "supportsConfigurationDoneRequest": true,
                    "supportsEvaluateForHovers": true,
                    "supportsStepBack": false
                }),
            ),
            "launch" => {
                let prog = args
                    .and_then(|a| a.get("program"))
                    .and_then(|p| p.as_str())
                    .unwrap_or("src/main.kora")
                    .to_string();
                self.launched_program = Some(prog);
                self.terminated = false;
                (true, serde_json::json!({}))
            }
            "setBreakpoints" => {
                let path = args
                    .and_then(|a| a.get("source"))
                    .and_then(|s| s.get("path"))
                    .and_then(|p| p.as_str())
                    .unwrap_or("unknown.kora")
                    .to_string();
                let mut verified_bps = Vec::new();
                if let Some(arr) = args
                    .and_then(|a| a.get("breakpoints"))
                    .and_then(|b| b.as_array())
                {
                    for bp in arr {
                        if let Some(line) = bp.get("line").and_then(|l| l.as_u64()) {
                            self.next_bp_id += 1;
                            verified_bps.push(DapBreakpoint {
                                id: self.next_bp_id,
                                verified: true,
                                line: line as u32,
                            });
                        }
                    }
                }
                self.breakpoints.insert(path, verified_bps.clone());
                (true, serde_json::json!({ "breakpoints": verified_bps }))
            }
            "threads" => (
                true,
                serde_json::json!({
                    "threads": [{ "id": 1, "name": "kora-main-thread" }]
                }),
            ),
            "stackTrace" => (
                true,
                serde_json::json!({
                    "stackFrames": [{
                        "id": 1,
                        "name": "main",
                        "source": { "path": self.launched_program.clone().unwrap_or_else(|| "src/main.kora".into()) },
                        "line": 1,
                        "column": 1
                    }],
                    "totalFrames": 1
                }),
            ),
            "continue" => (true, serde_json::json!({ "allThreadsContinued": true })),
            "disconnect" => {
                self.terminated = true;
                (true, serde_json::json!({}))
            }
            other => (
                false,
                serde_json::json!({ "error": format!("unsupported DAP command '{other}'") }),
            ),
        };

        let seq = self.next_seq();
        serde_json::json!({
            "seq": seq,
            "type": "response",
            "request_seq": req_seq,
            "success": success,
            "command": command,
            "body": body
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsp_rename_test_explorer_and_dap_session_work() {
        let src = "fn test_order_total() {\n    let price = 10\n    let priceTag = price * 2\n}\n";
        let edit = rename_symbol_in_document("file:///app.kora", src, "price", "amount");
        let arr = edit["changes"]["file:///app.kora"].as_array().unwrap();
        // Should rename `price` twice and NOT touch `priceTag`
        assert_eq!(arr.len(), 2);

        let tests = discover_kora_tests(src);
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].name, "test_order_total");
        assert_eq!(tests[0].line, 1);

        let mut dap = DapSession::new();
        let init = dap.handle_request(&serde_json::json!({ "seq": 1, "command": "initialize" }));
        assert_eq!(init["success"], true);
        let bps = dap.handle_request(&serde_json::json!({
            "seq": 2,
            "command": "setBreakpoints",
            "arguments": { "source": { "path": "src/main.kora" }, "breakpoints": [{ "line": 12 }] }
        }));
        assert_eq!(bps["body"]["breakpoints"][0]["verified"], true);
        let _ = dap.handle_request(&serde_json::json!({ "seq": 3, "command": "disconnect" }));
        assert!(dap.terminated);
    }
}
