use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::chat;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/chat", chat::store);
    route.post("/drilldown", chat::drilldown);
}
