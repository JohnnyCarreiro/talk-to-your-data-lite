//! The agent loop: LLM call → tool calls → results back to the model → repeat.
//!
//! Each step streams events to the browser (`text-delta`, `tool-call`, `tool-result`,
//! `error`, `finish`). The UI receives the full tool output (every row); the model only
//! receives a short summary (`model_output`) — fewer tokens and fewer invented numbers.

mod prompt;
mod trace;

pub use prompt::system as system_prompt;

use laravel::http::sse::{Event, Sender as EventSender};
use laravel::prelude::Json;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::llm::{self, LlmConfig, Message, ToolCall};
use crate::tools::{self, ToolState};
use trace::Trace;

/// One chat turn sent by the browser.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatRequest {
    pub messages: Vec<UiMessage>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    /// Drill-downs the user opened by clicking charts since the last message.
    #[serde(default)]
    pub ui_context: Vec<prompt::UiClick>,
}

/// A message as the browser keeps it: text plus the tool calls it rendered.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiMessage {
    pub role: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub tool_calls: Vec<UiToolCall>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiToolCall {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub args: Value,
    /// What the model saw for this call last time (the summary, not the rows).
    #[serde(default)]
    pub model_output: Option<String>,
}

/// Numbers about one answer, sent to the UI (the "Show stats" line) and kept in the trace.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnStats {
    pub total_ms: u128,
    /// LLM calls (agent steps).
    pub steps: usize,
    /// Time spent waiting on the LLM, all steps.
    pub llm_ms: u128,
    /// Wait for the first chunk of each step, summed (provider queue + prompt processing).
    pub llm_first_chunk_ms: u128,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub tool_calls: usize,
    /// Time running tools on the server (queries + shaping the output).
    pub tool_ms: u128,
    /// Time inside DuckDB, as each query reported it.
    pub query_ms: u64,
    pub models: Vec<String>,
}

const MAX_HISTORY: usize = 20;
const MAX_TEXT: usize = 4000;

/// Rebuilds the model conversation from the browser's history.
fn to_llm_messages(request: &ChatRequest) -> Vec<Message> {
    let locale = request.locale.as_deref().unwrap_or("en");
    let mut messages = vec![Message::system(prompt::system(locale, &request.ui_context))];
    let start = request.messages.len().saturating_sub(MAX_HISTORY);

    for message in &request.messages[start..] {
        let text: String = message.text.chars().take(MAX_TEXT).collect();
        match message.role.as_str() {
            "user" => messages.push(Message::user(text)),
            "assistant" => {
                let calls: Vec<ToolCall> = message
                    .tool_calls
                    .iter()
                    .map(|c| ToolCall {
                        id: c.id.clone(),
                        kind: "function".into(),
                        function: llm::FunctionCall {
                            name: c.name.clone(),
                            arguments: c.args.to_string(),
                        },
                    })
                    .collect();
                let text = (!text.is_empty()).then_some(text);
                if text.is_none() && calls.is_empty() {
                    continue;
                }
                messages.push(Message::assistant(text, calls));
                for call in &message.tool_calls {
                    let output = call
                        .model_output
                        .clone()
                        .unwrap_or_else(|| "{\"note\":\"shown to the user\"}".into());
                    messages.push(Message::tool(call.id.clone(), output));
                }
            }
            _ => {}
        }
    }
    messages
}

async fn emit(sender: &EventSender, name: &str, data: Value) -> laravel::Result<()> {
    sender.send(Event::new(name.to_owned(), Json(data))).await
}

const NEXT_STEPS: &str = "suggest_next_steps";
const HELD_NEXT_STEPS: &str = "{\"shown\":false,\"note\":\"Not shown yet. First write your comment on the results, \
then call suggest_next_steps once, at the very end.\"}";

/// Runs one tool call and streams it to the UI; returns what the model gets back.
async fn run_tool(
    sender: &EventSender,
    trace: &mut Trace,
    stats: &mut TurnStats,
    state: &mut ToolState,
    id: &str,
    name: &str,
    args: Value,
) -> laravel::Result<String> {
    emit(sender, "tool-call", json!({ "id": id, "name": name, "args": args })).await?;
    let started = std::time::Instant::now();
    let result = tools::execute(name, args.clone(), state).await;
    let ms = started.elapsed().as_millis();
    stats.tool_calls += 1;
    stats.tool_ms += ms;
    stats.query_ms += result.ui["elapsedMs"].as_u64().unwrap_or(0);
    trace.tool(name, &args, result.is_error, &result.model, &result.ui, ms);
    emit(
        sender,
        "tool-result",
        json!({
            "id": id,
            "name": name,
            "result": result.ui,
            "isError": result.is_error,
            "modelOutput": result.model,
        }),
    )
    .await?;
    Ok(result.model)
}

/// Runs the agent for one user message, streaming events to `sender`.
pub async fn run(request: ChatRequest, config: LlmConfig, sender: EventSender) -> laravel::Result<()> {
    let mut messages = to_llm_messages(&request);
    let specs = tools::specs();
    let mut state = ToolState::default();
    let mut commented = false;
    let mut shown_next_steps = false;
    let mut held_next_steps: Option<(String, Value)> = None;
    let started = std::time::Instant::now();
    let mut stats = TurnStats::default();
    let question = request
        .messages
        .iter()
        .rev()
        .find(|m| m.role == "user")
        .map(|m| m.text.as_str())
        .unwrap_or_default();
    let system = messages[0].content.clone().unwrap_or_default();
    let mut trace = Trace::start(
        question,
        request.locale.as_deref().unwrap_or("en"),
        request.model.as_deref(),
        &system,
        &specs,
    );

    for step in 0..config.max_steps {
        trace.begin_step();
        let llm_started = std::time::Instant::now();
        let outcome = llm::complete(&config, request.model.as_deref(), &messages, &specs, |delta: String| {
            let sender = sender.clone();
            async move { emit(&sender, "text-delta", json!({ "delta": delta })).await }
        })
        .await;

        stats.llm_ms += llm_started.elapsed().as_millis();
        stats.steps += 1;
        let (step_text, calls, model) = match outcome {
            Ok(done) => {
                stats.llm_first_chunk_ms += done.first_chunk_ms;
                stats.prompt_tokens += done.usage.prompt_tokens;
                stats.completion_tokens += done.usage.completion_tokens;
                if !stats.models.contains(&done.model) {
                    stats.models.push(done.model.clone());
                }
                (done.text, done.tool_calls, done.model)
            }
            Err(error) => {
                trace.error(&error.to_string());
                emit(&sender, "error", json!({ "message": error.to_string() })).await?;
                break;
            }
        };
        let parsed: Vec<(String, Value)> = calls
            .iter()
            .map(|c| {
                (
                    c.function.name.clone(),
                    serde_json::from_str(&c.function.arguments).unwrap_or(json!({})),
                )
            })
            .collect();
        trace.llm(&model, &step_text, &parsed);
        if step == 0 {
            emit(&sender, "model", json!({ "model": model })).await?;
        }
        commented |= !step_text.trim().is_empty();

        let text = (!step_text.is_empty()).then_some(step_text);
        messages.push(Message::assistant(text, calls.clone()));
        if calls.is_empty() {
            break;
        }

        let mut suggested = false;
        for (call, (name, args)) in calls.iter().zip(parsed) {
            // next steps asked for before the comment are written blind (the model has
            // not seen the results yet) and get asked for again after the comment:
            // hold them back and show them only if no better ones come
            if name == NEXT_STEPS && !commented {
                trace.tool(&name, &args, false, HELD_NEXT_STEPS, &json!({}), 0);
                messages.push(Message::tool(call.id.clone(), HELD_NEXT_STEPS.to_owned()));
                held_next_steps = Some((call.id.clone(), args));
                continue;
            }
            let output = run_tool(&sender, &mut trace, &mut stats, &mut state, &call.id, &name, args).await?;
            suggested |= name == NEXT_STEPS;
            messages.push(Message::tool(call.id.clone(), output));
        }
        if suggested {
            shown_next_steps = true;
        }

        // stop once the answer has a comment and next steps; otherwise one more call
        // would be spent just to finish
        if suggested && commented {
            break;
        }
    }

    if !shown_next_steps && let Some((id, args)) = held_next_steps {
        run_tool(&sender, &mut trace, &mut stats, &mut state, &id, NEXT_STEPS, args).await?;
    }

    stats.total_ms = started.elapsed().as_millis();
    let stats = serde_json::to_value(&stats).unwrap_or_default();
    trace.finish(&stats);
    emit(&sender, "stats", stats).await?;
    emit(&sender, "finish", json!({})).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_keeps_tool_summaries_not_rows() {
        let request: ChatRequest = serde_json::from_value(json!({
            "messages": [
                { "role": "user", "text": "top stores" },
                { "role": "assistant", "text": "Here they are", "toolCalls": [
                    { "id": "c1", "name": "rank_by", "args": { "metric": "revenue" }, "modelOutput": "{\"totalRows\":10}" }
                ]},
                { "role": "user", "text": "and by margin?" }
            ]
        }))
        .unwrap();
        let messages = to_llm_messages(&request);
        assert_eq!(messages.len(), 5); // system, user, assistant, tool, user
        assert_eq!(messages[3].content.as_deref(), Some("{\"totalRows\":10}"));
        assert_eq!(messages[2].tool_calls[0].function.name, "rank_by");
    }
}
