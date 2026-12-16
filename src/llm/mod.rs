//! Minimal OpenAI-compatible chat client (OpenRouter, NVIDIA NIM, ...).
//!
//! Streams `/chat/completions` with tool calling: text deltas go to a callback as they
//! arrive; the result carries the full text, the assembled tool calls and the finish reason. Models are tried
//! in order: if one fails before producing output, the next one is used.
//!
//! Free models queue: a stream may stay silent for a long while. Two idle timeouts keep a
//! stalled stream from hanging the chat: no first chunk within `first_chunk_secs` moves on
//! to the next model; silence longer than `idle_secs` after output started is an error.

use std::collections::BTreeMap;
use std::time::Duration;

use laravel::config::Section;
use laravel::http::client;
use laravel::stream::TryStreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Section)]
pub struct LlmConfig {
    /// OpenAI-compatible base URL.
    #[env("LLM_BASE_URL", default = "https://openrouter.ai/api/v1")]
    pub base_url: String,

    /// API key for the provider.
    #[env("LLM_API_KEY")]
    pub api_key: Option<String>,

    /// Models in order of preference; the next one is a fallback.
    #[env(
        "LLM_MODELS",
        default = "nvidia/nemotron-3.5-super-vl:free,nvidia/nemotron-3-ultra-550b-a55b:free,google/gemma-4-31b-it:free"
    )]
    pub models_csv: String,

    #[env("LLM_TEMPERATURE", default = 0.2)]
    pub temperature: f64,

    /// Max agent steps (LLM calls) per user message.
    #[env("LLM_MAX_STEPS", default = 8)]
    pub max_steps: usize,

    /// Seconds to wait for a model's first chunk before trying the next model.
    #[env("LLM_FIRST_CHUNK_TIMEOUT_SECS", default = 60)]
    pub first_chunk_secs: u64,

    /// Seconds of silence tolerated once a model started answering.
    #[env("LLM_IDLE_TIMEOUT_SECS", default = 90)]
    pub idle_secs: u64,
}

/// One message of the conversation, in the OpenAI wire format.
impl LlmConfig {
    /// Configured models, in order of preference.
    pub fn models(&self) -> Vec<String> {
        self.models_csv
            .split(',')
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Message {
    pub role: Role,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

impl Message {
    pub fn system(text: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: Some(text.into()),
            tool_calls: vec![],
            tool_call_id: None,
        }
    }

    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: Some(text.into()),
            tool_calls: vec![],
            tool_call_id: None,
        }
    }

    pub fn assistant(text: Option<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: Role::Assistant,
            content: text,
            tool_calls,
            tool_call_id: None,
        }
    }

    pub fn tool(call_id: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            role: Role::Tool,
            content: Some(output.into()),
            tool_calls: vec![],
            tool_call_id: Some(call_id.into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type", default = "function_kind")]
    pub kind: String,
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FunctionCall {
    pub name: String,
    /// JSON-encoded arguments, exactly as the model wrote them.
    pub arguments: String,
}

fn function_kind() -> String {
    "function".to_owned()
}

/// A tool the model may call: name, description and JSON Schema of its input.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Completion {
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: String,
    pub model: String,
    /// Token counts reported by the provider (zero when it reports none).
    pub usage: Usage,
    /// Time until the first chunk arrived (queue + prompt processing).
    pub first_chunk_ms: u128,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("LLM_API_KEY is not set")]
    MissingKey,
    #[error("all models failed; last error: {0}")]
    AllModelsFailed(String),
    #[error("{0}")]
    Stream(String),
}

/// Streams one completion. `on_text` receives text deltas as they arrive.
pub async fn complete<F>(
    config: &LlmConfig,
    preferred: Option<&str>,
    messages: &[Message],
    tools: &[ToolSpec],
    mut on_text: impl FnMut(String) -> F,
) -> Result<Completion, LlmError>
where
    F: Future<Output = laravel::Result<()>>,
{
    let key = config
        .api_key
        .as_deref()
        .filter(|k| !k.is_empty())
        .ok_or(LlmError::MissingKey)?;
    let models = model_order(&config.models(), preferred);
    let tools_json: Vec<Value> = tools
        .iter()
        .map(|t| json!({ "type": "function", "function": { "name": t.name, "description": t.description, "parameters": t.parameters } }))
        .collect();

    let mut last_error = String::from("no models configured");
    for model in models {
        let body = json!({
            "model": model,
            "stream": true,
            "stream_options": { "include_usage": true },
            "temperature": config.temperature,
            "messages": messages,
            "tools": tools_json,
        });
        let started = std::time::Instant::now();
        let first_chunk = Duration::from_secs(config.first_chunk_secs);
        let idle = Duration::from_secs(config.idle_secs);
        let request = client::post(format!("{}/chat/completions", config.base_url.trim_end_matches('/')))
            .token(key)
            .json(body)
            .stream();

        let response = match tokio::time::timeout(first_chunk, request).await {
            Ok(Ok(r)) if r.successful() => r,
            Ok(Ok(r)) => {
                last_error = format!("{model}: HTTP {}", r.status());
                continue;
            }
            Ok(Err(e)) => {
                last_error = format!("{model}: {e}");
                continue;
            }
            Err(_) => {
                last_error = format!("{model}: no response in {}s", config.first_chunk_secs);
                continue;
            }
        };

        let mut events = response.events();
        let mut produced = false;
        let mut calls: BTreeMap<u64, ToolCall> = BTreeMap::new();
        let mut finish_reason = String::from("stop");
        let mut text = String::new();
        let mut usage = Usage::default();
        let mut first_chunk_ms = 0u128;

        loop {
            let wait = if produced { idle } else { first_chunk };
            let next = match tokio::time::timeout(wait, events.try_next()).await {
                Ok(next) => next,
                Err(_) if !produced => {
                    last_error = format!("{model}: no output in {}s", config.first_chunk_secs);
                    break;
                }
                Err(_) => {
                    return Err(LlmError::Stream(format!(
                        "{model} stopped responding for {}s, please try again",
                        config.idle_secs
                    )));
                }
            };
            let event = match next {
                Ok(Some(event)) => event,
                Ok(None) => break,
                Err(e) if !produced => {
                    last_error = format!("{model}: {e}");
                    break;
                }
                Err(e) => return Err(LlmError::Stream(e.to_string())),
            };
            if event.data() == "[DONE]" {
                break;
            }
            let Ok(chunk) = event.json::<Value>() else { continue };
            if first_chunk_ms == 0 {
                first_chunk_ms = started.elapsed().as_millis();
            }
            if let Some(u) = chunk.get("usage").filter(|u| u.is_object()) {
                usage = Usage {
                    prompt_tokens: u["prompt_tokens"].as_u64().unwrap_or(usage.prompt_tokens),
                    completion_tokens: u["completion_tokens"].as_u64().unwrap_or(usage.completion_tokens),
                };
            }
            if let Some(message) = chunk["error"]["message"].as_str() {
                if produced {
                    return Err(LlmError::Stream(message.to_owned()));
                }
                last_error = format!("{model}: {message}");
                break;
            }
            let choice = &chunk["choices"][0];
            if let Some(delta) = choice["delta"]["content"].as_str().filter(|t| !t.is_empty()) {
                produced = true;
                text.push_str(delta);
                on_text(delta.to_owned())
                    .await
                    .map_err(|e| LlmError::Stream(e.to_string()))?;
            }
            if let Some(deltas) = choice["delta"]["tool_calls"].as_array() {
                produced = true;
                merge_tool_call_deltas(&mut calls, deltas);
            }
            if let Some(reason) = choice["finish_reason"].as_str() {
                finish_reason = reason.to_owned();
            }
        }

        if produced {
            return Ok(Completion {
                text,
                tool_calls: calls.into_values().collect(),
                finish_reason,
                model,
                usage,
                first_chunk_ms,
            });
        }
    }
    Err(LlmError::AllModelsFailed(last_error))
}

/// The model picked in the UI goes first; the configured list stays as fallback.
fn model_order(configured: &[String], preferred: Option<&str>) -> Vec<String> {
    let mut order: Vec<String> = Vec::new();
    if let Some(p) = preferred.filter(|p| configured.iter().any(|m| m == p)) {
        order.push(p.to_owned());
    }
    order.extend(configured.iter().filter(|m| Some(m.as_str()) != preferred).cloned());
    order
}

/// Tool calls arrive in fragments keyed by `index`: id and name once, arguments in pieces.
fn merge_tool_call_deltas(calls: &mut BTreeMap<u64, ToolCall>, deltas: &[Value]) {
    for delta in deltas {
        let index = delta["index"].as_u64().unwrap_or(calls.len() as u64);
        let call = calls.entry(index).or_insert_with(|| ToolCall {
            id: String::new(),
            kind: function_kind(),
            function: FunctionCall {
                name: String::new(),
                arguments: String::new(),
            },
        });
        if let Some(id) = delta["id"].as_str() {
            call.id = id.to_owned();
        }
        if let Some(name) = delta["function"]["name"].as_str() {
            call.function.name.push_str(name);
        }
        if let Some(args) = delta["function"]["arguments"].as_str() {
            call.function.arguments.push_str(args);
        }
    }
    for (index, call) in calls.iter_mut() {
        if call.id.is_empty() {
            call.id = format!("call_{index}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferred_model_goes_first_only_if_configured() {
        let configured = vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(model_order(&configured, Some("b")), vec!["b", "a"]);
        assert_eq!(model_order(&configured, Some("evil")), vec!["a", "b"]);
    }

    #[test]
    fn merges_fragmented_tool_calls() {
        let mut calls = BTreeMap::new();
        merge_tool_call_deltas(
            &mut calls,
            &[json!({"index":0,"id":"c1","function":{"name":"rank_by","arguments":"{\"me"}})],
        );
        merge_tool_call_deltas(&mut calls, &[json!({"index":0,"function":{"arguments":"tric\":1}"}})]);
        let call = &calls[&0];
        assert_eq!(call.function.name, "rank_by");
        assert_eq!(call.function.arguments, "{\"metric\":1}");
    }
}
