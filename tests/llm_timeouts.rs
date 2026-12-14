//! A stalled model stream must not hang the chat: the client gives up on a silent model
//! (and tries the next one) or reports an error once an answer stops mid-way.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

use app::llm::{self, LlmConfig, LlmError, Message};
use laravel::testing::prelude::*;

/// A local "provider" that answers with SSE headers, sends `chunks`, then goes silent.
fn stalling_provider(chunks: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let _ = stream
                .write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n\r\n{chunks}").as_bytes());
            let _ = stream.flush();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(30));
                drop(stream);
            });
        }
    });
    format!("http://{addr}")
}

fn config(base_url: String) -> LlmConfig {
    LlmConfig {
        base_url,
        api_key: Some("test-key".into()),
        models_csv: "silent/model".into(),
        temperature: 0.0,
        max_steps: 1,
        first_chunk_secs: 1,
        idle_secs: 1,
    }
}

async fn ask(config: &LlmConfig) -> Result<llm::Completion, LlmError> {
    llm::complete(config, None, &[Message::user("hi")], &[], |_| async {
        Ok::<_, laravel::Error>(())
    })
    .await
}

#[laravel::test]
async fn silent_model_is_skipped_after_first_chunk_timeout(_app: Application) {
    let config = config(stalling_provider(""));
    let err = ask(&config).await.unwrap_err();
    assert!(
        matches!(err, LlmError::AllModelsFailed(ref m) if m.contains("no output in 1s")),
        "{err}"
    );
}

#[laravel::test]
async fn answer_that_stops_midway_is_an_error(_app: Application) {
    let config = config(stalling_provider(
        "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n",
    ));
    let err = ask(&config).await.unwrap_err();
    assert!(
        matches!(err, LlmError::Stream(ref m) if m.contains("stopped responding")),
        "{err}"
    );
}
