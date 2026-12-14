//! `POST /api/chat` (agent, streamed as SSE) and `POST /api/drilldown` (no LLM).

use laravel::http::sse::EventStream;
use laravel::prelude::*;

use crate::agent::{self, ChatRequest};
use crate::analytics::Warehouse;
use crate::llm::LlmConfig;
use crate::tools::drilldown::{self, DrilldownRequest};

/// Rejects cross-site calls: when the browser sends an Origin, it must match the Host.
/// Reads the JSON body into any serde type (these payloads are free-form, not form input).
fn body<T: serde::de::DeserializeOwned>(request: &Request) -> laravel::Result<T> {
    let bytes = request.content().map(|b| b.to_vec()).unwrap_or_default();
    serde_json::from_slice(&bytes).map_err(|e| laravel::Error::new(400, e))
}

fn same_origin(request: &Request) -> bool {
    let Some(origin) = request.header("origin") else {
        return true;
    };
    let host = request.header("host").unwrap_or_default();
    origin
        .split("://")
        .nth(1)
        .is_some_and(|o| o.trim_end_matches('/') == host)
}

pub async fn store(request: Request) -> laravel::Result<Response> {
    if !same_origin(&request) {
        return Ok(Json(serde_json::json!({ "error": "Cross-origin requests are not allowed." })).with_status(403));
    }
    let chat: ChatRequest = body(&request)?;
    let config = laravel::config().section::<LlmConfig>().clone();
    Ok(EventStream::channel(async move |sender| agent::run(chat, config, sender).await).into_response())
}

pub async fn drilldown(request: Request) -> laravel::Result<Response> {
    if !same_origin(&request) {
        return Ok(Json(serde_json::json!({ "error": "Cross-origin requests are not allowed." })).with_status(403));
    }
    let input: DrilldownRequest = body(&request)?;
    match drilldown::drilldown(&Warehouse::from_env(), &input).await {
        Ok(body) => Ok(Json(body).into_response()),
        Err(error) => Ok(Json(serde_json::json!({ "error": error.to_string() })).with_status(422)),
    }
}
