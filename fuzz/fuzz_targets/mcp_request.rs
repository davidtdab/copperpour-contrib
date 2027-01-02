//! One line of the stdio transport: JSON, then the JSON-RPC and MCP envelopes, then
//! a `tools/call`. The only tool returns its arguments, so no input can touch a file.
#![no_main]

use copperpour_tool_api::mcp::handler::McpHandler;
use copperpour_tool_api::mcp::protocol::CallToolResult;
use copperpour_tool_api::tools::{ServerConfig, ToolDef};
use libfuzzer_sys::fuzz_target;
use serde_json::{Value, json};
use std::sync::{Arc, LazyLock};
use tokio::runtime::{Builder, Runtime};

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_current_thread().build().expect("a runtime"));

fn echo() -> ToolDef {
    ToolDef::new(
        "echo",
        "Return the arguments.",
        json!({
            "type": "object",
            "properties": {
                "text": {"type": "string"},
                "count": {"type": "integer", "minimum": 0}
            },
            "required": ["text"]
        }),
        Arc::new(|args, _| {
            let result = CallToolResult::json(args);
            Box::pin(async move { Ok(result) })
        }),
    )
}

fuzz_target!(|line: &str| {
    let Ok(message) = serde_json::from_str::<Value>(line.trim()) else {
        return;
    };
    let id = message.get("id").cloned();
    let response = RUNTIME.block_on(async {
        // A handler of its own: what one input loads or records must not reach the next.
        let handler = McpHandler::from_tools(ServerConfig::default(), vec![("echo", vec![echo()])])
            .await
            .expect("a handler");
        handler.handle_message(message).await
    });
    if let Some(response) = response {
        assert_ne!(response.result.is_some(), response.error.is_some());
        assert!(response.id.is_null() || Some(&response.id) == id.as_ref());
        serde_json::to_string(&response).expect("the response serializes");
    }
});
