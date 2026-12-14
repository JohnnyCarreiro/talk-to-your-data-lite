use laravel::inertia::{self, Page, props};

use crate::llm::LlmConfig;

pub async fn show() -> Page {
    let models = laravel::config().section::<LlmConfig>().models();
    inertia::render("Chat", props! { models => models })
}
