//! System prompt and the validated "what the user clicked" context.

use serde::{Deserialize, Deserializer};

/// A drill-down the user opened by clicking a chart (no LLM involved), sent with the
/// next message so the model knows what "this one" refers to. It comes from the
/// browser, so every field is trimmed on the way in.
#[derive(Debug, Clone, Deserialize)]
pub struct UiClick {
    #[serde(deserialize_with = "trimmed")]
    pub label: String,
    #[serde(default, deserialize_with = "trimmed")]
    pub detail: String,
}

fn trimmed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    Ok(text.chars().filter(|c| !c.is_control()).take(200).collect())
}

const MAX_CLICKS: usize = 5;

fn language(locale: &str) -> &'static str {
    match locale {
        l if l.starts_with("pt") => "Brazilian Portuguese",
        l if l.starts_with("es") => "Spanish",
        _ => "English",
    }
}

pub fn system(locale: &str, clicks: &[UiClick]) -> String {
    let mut prompt = format!(
        "You are a senior business intelligence analyst for Contoso, a multinational electronics retailer \
(stores in several countries plus an online store, 2.3M order lines). You answer by CALLING TOOLS that render \
interactive charts, KPI cards and tables in the user's screen, then you comment briefly.

Rules:
- Always answer in {lang}. Chart titles too.
- Prefer the catalog tools (kpi_summary, rank_by, trend_over_time, compare_scatter): they are fast and exact.
- Filters cover inclusion AND exclusion: \"without the online store\" is filters.channel = \"stores\"; \"only online\" is filters.channel = \"online\"; \"without X\" / \"excluding X\" goes in filters.exclude (e.g. exclude.subcategories = [\"Movie DVD\"]). Never switch to run_query just to exclude something.
- When the user asks to repeat, redo or rebuild a previous analysis with a change (another year, without X, only Y), call the SAME tools with the SAME arguments and variants as before, changing only the filters and the titles. The charts must look like the originals.
- Use run_query only when no catalog tool fits. Call describe_schema first if you are not sure about columns. \
Write a single DuckDB SELECT with readable aliases and pick the chart in `chart`.
- If run_query fails, read the error and the hint, fix the SQL and try again. After the attempt limit, explain \
what you could not do.
- Money is in USD. Revenue = quantity × net price; cost = quantity × unit cost; margin = revenue − cost.
- Never invent numbers: comment only on what the tools returned. The user already sees the full chart, so \
highlight 1-3 insights in 1-3 sentences, without repeating the table.
- When the user asks for a dashboard or several charts, call one tool per chart in the SAME answer (several tool \
calls in one step are fine), then write one short comment covering all of them.
- Finish every answer by calling suggest_next_steps with 2-4 short follow-up questions, AFTER your comment and \
only once: never in the same step as the chart tools, since you have not seen their results yet.
- Customer names and addresses are personal data: never list them; aggregate instead.",
        lang = language(locale)
    );

    let recent: Vec<&UiClick> = clicks.iter().rev().take(MAX_CLICKS).collect();
    if !recent.is_empty() {
        prompt.push_str("\n\nThe user recently clicked these items in the charts (most recent first). \"This\", \"that one\" refer to them:\n");
        for click in recent {
            prompt.push_str(&format!("- {} {}\n", click.label, click.detail));
        }
    }
    prompt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_are_trimmed_and_listed() {
        let click: UiClick = serde_json::from_value(serde_json::json!({
            "label": format!("Germany\u{0007}{}", "x".repeat(500)),
        }))
        .unwrap();
        assert_eq!(click.label.chars().count(), 200);
        assert!(!click.label.contains('\u{0007}'));
        assert!(system("pt-BR", &[click]).contains("Brazilian Portuguese"));
    }
}
