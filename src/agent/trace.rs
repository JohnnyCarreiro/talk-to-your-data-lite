//! Per-turn trace of what the agent did: which model answered, which tools (= UI
//! components) it called with which arguments, what the model saw back and how long
//! each step took. One line per step goes to the server console; the full record,
//! including the instructions sent (system prompt + tool specs), goes to
//! `storage/app/traces/<timestamp>.json`.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::llm::ToolSpec;

pub struct Trace {
    started: Instant,
    step_started: Instant,
    record: Value,
}

impl Trace {
    pub fn start(question: &str, locale: &str, preferred: Option<&str>, system: &str, specs: &[ToolSpec]) -> Self {
        println!(
            "[agent] ask  locale={locale} model={} \"{}\"",
            preferred.unwrap_or("auto"),
            short(question, 120)
        );
        let tools: Vec<Value> = specs
            .iter()
            .map(|s| json!({ "name": s.name, "description": s.description, "parameters": s.parameters }))
            .collect();
        Self {
            started: Instant::now(),
            step_started: Instant::now(),
            record: json!({
                "question": question,
                "locale": locale,
                "preferredModel": preferred,
                "instructions": { "system": system, "tools": tools },
                "steps": [],
            }),
        }
    }

    /// Marks the start of an LLM call.
    pub fn begin_step(&mut self) {
        self.step_started = Instant::now();
    }

    /// Records what one LLM call returned.
    pub fn llm(&mut self, model: &str, text: &str, calls: &[(String, Value)]) {
        let ms = self.step_started.elapsed().as_millis();
        let names: Vec<&str> = calls.iter().map(|(n, _)| n.as_str()).collect();
        println!(
            "[agent] step model={model} {ms}ms text={}ch tools=[{}]",
            text.chars().count(),
            names.join(", ")
        );
        self.steps().push(json!({
            "model": model,
            "llmMs": ms,
            "text": text,
            "toolCalls": [],
        }));
    }

    /// Records one tool execution (the tool name is the UI component rendered).
    pub fn tool(&mut self, name: &str, args: &Value, is_error: bool, model_output: &str, ui: &Value, ms: u128) {
        let rows = ui["rows"]
            .as_array()
            .or(ui["points"].as_array())
            .or(ui["items"].as_array())
            .map(Vec::len);
        println!(
            "[agent]   {} {name} {ms}ms{} args={}",
            if is_error { "✗" } else { "✓" },
            rows.map(|r| format!(" rows={r}")).unwrap_or_default(),
            short(&args.to_string(), 240)
        );
        if let Some(step) = self.steps().last_mut()
            && let Some(c) = step["toolCalls"].as_array_mut()
        {
            c.push(json!({
                "component": name,
                "args": args,
                "isError": is_error,
                "ms": ms,
                "rowsToUi": rows,
                "modelOutput": model_output,
            }))
        }
    }

    pub fn error(&mut self, message: &str) {
        println!("[agent] error {message}");
        self.record["error"] = json!(message);
    }

    /// Prints the summary line and writes the full record; failures to write are logged, not fatal.
    pub fn finish(mut self, stats: &Value) {
        let ms = self.started.elapsed().as_millis();
        self.record["totalMs"] = json!(ms);
        self.record["stats"] = stats.clone();
        println!(
            "[agent] stats llm={}ms (first chunk {}ms) tokens={}→{} tools={}ms duckdb={}ms",
            stats["llmMs"],
            stats["llmFirstChunkMs"],
            stats["promptTokens"],
            stats["completionTokens"],
            stats["toolMs"],
            stats["queryMs"]
        );
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let dir = laravel::config().app.storage_path("app/traces");
        let file = dir.join(format!("{stamp}.json"));
        let written = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(&file, serde_json::to_string_pretty(&self.record).unwrap_or_default()));
        match written {
            Ok(()) => println!("[agent] done {ms}ms → {}", file.display()),
            Err(e) => println!("[agent] done {ms}ms (trace not written: {e})"),
        }
    }

    fn steps(&mut self) -> &mut Vec<Value> {
        self.record["steps"].as_array_mut().expect("steps is an array")
    }
}

fn short(text: &str, max: usize) -> String {
    let flat = text.replace('\n', " ");
    if flat.chars().count() <= max {
        flat
    } else {
        format!("{}…", flat.chars().take(max).collect::<String>())
    }
}
