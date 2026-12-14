use laravel::console::{Console, command};

use crate::tools::{self, ToolState};

/// Run one GenUI tool with JSON arguments (no LLM) and print its UI output.
#[command("tools:run")]
async fn tools_run(
    /// Tool name, e.g. rank_by.
    name: String,
    /// JSON arguments.
    args: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let args: serde_json::Value = serde_json::from_str(&args)?;
    let result = tools::execute(&name, args, &mut ToolState::default()).await;
    console.line(serde_json::to_string_pretty(&result.ui)?);
    console.line(format!("--- model: {}", result.model));
    if result.is_error {
        console.error("tool returned an error");
    }
    Ok(())
}
