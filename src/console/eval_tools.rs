//! `eval:tools` — does each configured model pick the right tool, with valid arguments?
//!
//! One LLM call per question (the first step of the agent). A case passes when the first
//! tool called is one of the accepted tools AND running it with the model's arguments
//! succeeds. Results go to the console and to `storage/app/eval/<timestamp>.json`.

use std::time::Instant;

use laravel::console::{Console, command};
use serde_json::{Value, json};

use crate::agent::system_prompt;
use crate::llm::{self, LlmConfig, Message};
use crate::tools::{self, ToolState};

/// (question, accepted first tools)
const CASES: &[(&str, &[&str])] = &[
    ("How did we do in 2024 compared with 2023?", &["kpi_summary"]),
    ("Top 10 stores by revenue", &["rank_by"]),
    ("Monthly revenue trend by category since 2022", &["trend_over_time"]),
    ("Which brands sell the most units in Europe?", &["rank_by"]),
    ("Compare stores: revenue versus number of orders", &["compare_scatter"]),
    ("What share of revenue does each product category have?", &["rank_by"]),
    ("Average delivery time by store country", &["rank_by"]),
    ("Which customer age band spends the most?", &["rank_by"]),
    (
        "What is the average number of lines per order, by year?",
        &["run_query", "describe_schema"],
    ),
    ("Which tables and columns do you have?", &["describe_schema"]),
    (
        "Como foi a receita da loja online em 2025?",
        &["kpi_summary", "trend_over_time", "rank_by"],
    ),
    (
        "Quais subcategorias mais cresceram em receita de 2023 para 2024?",
        &["run_query", "describe_schema", "rank_by"],
    ),
];

/// Evaluate tool selection for every configured model (or only `--model`).
#[command("eval:tools")]
async fn eval_tools(
    /// Evaluate only this model.
    #[arg(long)]
    model: Option<String>,
    /// Seconds to wait between calls (free tiers are rate limited).
    #[arg(long, default_value_t = 3)]
    pause: u64,
    console: &mut Console,
) -> laravel::Result<()> {
    let config = laravel::config().section::<LlmConfig>().clone();
    let models: Vec<String> = match model {
        Some(m) => vec![m],
        None => config.models(),
    };
    let specs = tools::specs();
    let mut report = Vec::new();

    for model in &models {
        // one model at a time: no fallback, so failures are attributed correctly
        let only = LlmConfig {
            models_csv: model.clone(),
            ..config.clone()
        };
        console.info(format!("\n{model}"));
        let (mut passed, mut total_ms) = (0, 0u128);
        let mut cases = Vec::new();

        for (question, accepted) in CASES {
            let started = Instant::now();
            let messages = vec![Message::system(system_prompt("en", &[])), Message::user(*question)];
            let outcome = llm::complete(&only, None, &messages, &specs, |_| async { Ok(()) }).await;
            let ms = started.elapsed().as_millis();
            total_ms += ms;

            let (picked, ok, note) = match outcome {
                Ok(done) => match done.tool_calls.first() {
                    Some(call) => {
                        let args: Value = serde_json::from_str(&call.function.arguments).unwrap_or(json!({}));
                        let result = tools::execute(&call.function.name, args, &mut ToolState::default()).await;
                        let right = accepted.contains(&call.function.name.as_str());
                        let note = if result.is_error {
                            result.model.chars().take(120).collect()
                        } else {
                            String::new()
                        };
                        (call.function.name.clone(), right && !result.is_error, note)
                    }
                    None => ("(text only)".into(), false, done.text.chars().take(80).collect()),
                },
                Err(e) => ("(error)".into(), false, e.to_string().chars().take(120).collect()),
            };
            if ok {
                passed += 1;
            }
            console.line(format!(
                "  {} {:<60} -> {:<18} {:>6} ms {}",
                if ok { "✓" } else { "✗" },
                question.chars().take(60).collect::<String>(),
                picked,
                ms,
                note
            ));
            cases.push(json!({ "question": question, "expected": accepted, "picked": picked, "ok": ok, "ms": ms, "note": note }));
            tokio::time::sleep(std::time::Duration::from_secs(pause)).await;
        }

        let avg = total_ms / CASES.len() as u128;
        console.success(format!("  {passed}/{} correct · avg {avg} ms", CASES.len()));
        report.push(json!({ "model": model, "passed": passed, "total": CASES.len(), "avgMs": avg, "cases": cases }));
    }

    let dir = laravel::config().app.storage_path("app/eval");
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{}.json", chrono_stamp()));
    std::fs::write(&file, serde_json::to_string_pretty(&report)?)?;
    console.line(format!("\nReport: {}", file.display()));
    Ok(())
}

fn chrono_stamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    secs.to_string()
}
