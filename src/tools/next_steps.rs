//! `suggest_next_steps`: follow-up buttons (always the last call of an answer).

use serde::Deserialize;
use serde_json::json;

use super::ToolResult;
use crate::llm::ToolSpec;

#[derive(Debug, Deserialize)]
pub struct NextStepsInput {
    #[serde(default)]
    suggestions: Vec<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "suggest_next_steps",
        description: "Shows 2-4 follow-up questions as buttons. Call it LAST, after your comment, in every answer."
            .into(),
        parameters: json!({
            "type": "object",
            "required": ["suggestions"],
            "properties": {
                "suggestions": { "type": "array", "minItems": 1, "maxItems": 4, "items": { "type": "string" },
                                 "description": "Short questions the user can click, in the response language" }
            }
        }),
    }
}

pub fn execute(input: NextStepsInput) -> ToolResult {
    let suggestions: Vec<String> = input
        .suggestions
        .into_iter()
        .map(|s| s.chars().filter(|c| !c.is_control()).take(140).collect::<String>())
        .filter(|s| !s.trim().is_empty())
        .take(4)
        .collect();
    ToolResult::ok(json!({ "suggestions": suggestions }), json!({ "shown": true }))
}
