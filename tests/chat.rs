use laravel::http::client;
use laravel::testing::prelude::*;

fn warehouse_ready() -> bool {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data/contoso.duckdb")
        .exists()
}

/// A fake OpenAI-compatible stream: first a rank_by call, then a comment.
fn fake_llm() -> client::HttpFake {
    client::fake()
        .with(
            "openrouter.ai/*",
            client::sequence()
                .push(
                    client::response().header("content-type", "text/event-stream").body(concat!(
                        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"rank_by\",\"arguments\":\"\"}}]}}]}\n\n",
                        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"title\\\":\\\"Top\\\",\\\"dimension\\\":\\\"country\\\",\\\"metric\\\":\\\"revenue\\\",\\\"limit\\\":3}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n",
                        "data: [DONE]\n\n",
                    )),
                )
                .push(
                    client::response().header("content-type", "text/event-stream").body(concat!(
                        "data: {\"choices\":[{\"delta\":{\"content\":\"Online leads.\"},\"finish_reason\":\"stop\"}]}\n\n",
                        "data: [DONE]\n\n",
                    )),
                ),
        )
}

#[laravel::test]
async fn chat_streams_tool_results_and_text(app: Application) {
    if !warehouse_ready() {
        eprintln!("skipped: run `cargo run -- data:setup` first");
        return;
    }
    let _http = fake_llm();
    app.post("/api/chat")
        .json(json!({ "messages": [{ "role": "user", "text": "top countries by revenue" }] }))
        .await
        .assert_ok()
        .assert_see("event: tool-call")
        .assert_see("event: tool-result")
        .assert_see("United States")
        .assert_see("Online leads.")
        .assert_see("event: finish");
}

#[laravel::test]
async fn chat_rejects_cross_origin_requests(app: Application) {
    app.post("/api/chat")
        .header("origin", "https://evil.example")
        .json(json!({ "messages": [] }))
        .await
        .assert_status(403);
}

#[laravel::test]
async fn drilldown_returns_a_dashboard_for_the_clicked_item(app: Application) {
    if !warehouse_ready() {
        eprintln!("skipped: run `cargo run -- data:setup` first");
        return;
    }
    app.post("/api/drilldown")
        .json(json!({ "dimension": "country", "value": "Germany", "filters": { "yearFrom": 2024 } }))
        .await
        .assert_ok()
        .assert_see("topProducts")
        .assert_see("\"value\":\"Germany\"");
}

#[laravel::test]
async fn drilldown_rejects_unknown_dimensions(app: Application) {
    app.post("/api/drilldown")
        .json(json!({ "dimension": "salary", "value": "x" }))
        .await
        .assert_status(422);
}
