//! TOON encoder / decoder using the `toon_rust` crate.

use crate::traits::ToolDefinition;
use toon_rust::{EncodeOptions, decode, encode};

/// Encode a list of tool definitions into a TOON string.
///
/// TOON's tabular arrays only support primitive cells, so `input_schema`
/// (an arbitrary JSON object) is serialized as a JSON string. Passing the
/// raw schema makes `toon_rust::encode` fail and silently disables TOON.
pub fn encode_tools(tools: &[ToolDefinition]) -> Option<String> {
    let tools_json: Vec<serde_json::Value> = tools
        .iter()
        .map(|tool| {
            serde_json::json!({
                "name": tool.name,
                "description": tool.description,
                "input_schema": serde_json::to_string(&tool.input_schema).ok(),
            })
        })
        .collect();
    encode(
        &serde_json::Value::Array(tools_json),
        Some(&EncodeOptions::default()),
    )
    .ok()
}

/// Decode a TOON-encoded skill content back to a plain string.
pub fn decode_skill(content: &str) -> Option<String> {
    decode(content, None)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tool(name: &str, description: &str, input_schema: serde_json::Value) -> ToolDefinition {
        ToolDefinition {
            name: name.into(),
            description: description.into(),
            input_schema,
        }
    }

    #[test]
    fn encode_tools_produces_toon_with_tool_name_and_schema() {
        let tools = vec![tool(
            "search",
            "Find files",
            json!({"type": "object", "properties": {"query": {"type": "string"}}}),
        )];

        let encoded = encode_tools(&tools).expect("encode tools");
        assert!(encoded.contains("search"));
        assert!(encoded.contains("Find files"));
        assert!(encoded.contains("input_schema"));
        assert!(encoded.contains("properties"));
    }

    #[test]
    fn encode_tools_handles_empty_list() {
        let encoded = encode_tools(&[]).expect("encode empty tools");
        assert_eq!(encoded, "[0]:");
    }

    #[test]
    fn decode_skill_returns_none_for_non_string_payload() {
        let encoded =
            toon_rust::encode(&json!({"a": 1}), Some(&toon_rust::EncodeOptions::default()))
                .unwrap();
        assert_eq!(decode_skill(&encoded), None);
    }

    #[test]
    fn decode_skill_returns_none_for_invalid_input() {
        assert_eq!(decode_skill("not: [valid"), None);
    }
}
