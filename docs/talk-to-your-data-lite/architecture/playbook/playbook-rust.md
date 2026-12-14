# Playbook (Rust addendum)

Rust-specific conventions. Read together with `playbook-base.md` — this file fills in the language-specific details for: errors, lints, cargo, code shape, examples.

## 1. Workspace structure

A Rust project is a Cargo workspace. The repo-root `Cargo.toml` declares members and shared lints / dependencies:

```toml
[workspace]
resolver = "2"
members = ["crates/*"]

[workspace.package]
edition = "2024"
license = "MIT OR Apache-2.0"
rust-version = "1.85"

[workspace.lints.rust]
unsafe_code = "forbid"
unreachable_pub = "warn"
unused_must_use = "deny"

[workspace.lints.clippy]
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
todo = "warn"
unimplemented = "warn"
indexing_slicing = "warn"
dbg_macro = "warn"

[workspace.dependencies]
thiserror = "2"
serde = { version = "1", features = ["derive"] }
toml = "0.8"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
```

`unsafe_code = "forbid"` is non-negotiable. If you ever need `unsafe`, raise an ADR.

`unwrap_used` / `expect_used` / `panic` are `warn`; CI runs `cargo clippy --workspace --all-targets -- -D warnings`, which converts them to errors.

## 2. Crate layout (DDD-shaped, medium / large tier)

```
crates/<context>/
├── Cargo.toml
├── AGENTS.md
├── src/
│   ├── lib.rs                    # public API — re-exports only
│   ├── error.rs                  # Error enum + Result<T> typedef
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── <aggregate>.rs        # one file per aggregate root
│   │   ├── <value_object>.rs
│   │   └── events.rs             # published domain events
│   ├── application/
│   │   ├── mod.rs
│   │   ├── ports.rs              # repository traits + external service traits
│   │   ├── <use_case>.rs         # one file, one function
│   │   └── on_<event_name>.rs    # cross-context subscribers
│   └── infra/
│       ├── pg_<aggregate>_repository.rs
│       ├── <provider>_<port>.rs  # e.g. openai_llm.rs
│       └── http.rs               # axum handlers (if applicable)
└── tests/
    └── <use_case>.rs             # integration tests
```

For lighter projects (prototype / small), collapse: a single flat `src/` with one file per concept. Promote when a context grows past ~5 files.

## 3. `lib.rs` is the public API

```rust
//! See AGENTS.md at the crate root for conventions.

pub mod application;
pub mod domain;
pub mod infra;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

// Re-exports — the *only* surface other crates may consume.
pub use application::do_x::{do_x, DoXError, DoXInput};
pub use domain::events::{XCreated, DomainEvent};
pub use domain::x::{X, XStatus};
```

Anything not in `lib.rs` is internal. Violating crates hit a compile error.

## 4. Errors

### 4.1 Library crates use `thiserror`

```rust
// crates/<ctx>/src/error.rs

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid manifest at {path}: {reason}")]
    InvalidManifest { path: PathBuf, reason: String },
    #[error("ats score {0} too low to publish (minimum: 70)")]
    AtsScoreTooLow(u8),
}

pub type Result<T> = std::result::Result<T, Error>;
```

### 4.2 The CLI / binary has its own typed Error — no `anyhow`

```rust
// crates/<bin>/src/error.rs

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error(transparent)]
    Core(#[from] sandbox_core::Error),
    #[error(transparent)]
    Docker(#[from] sandbox_docker::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("clap: {0}")]
    Clap(#[from] clap::Error),
}

pub(crate) type Result<T> = std::result::Result<T, Error>;
```

`main()` is a thin shim that prints the error chain and exits with a code:

```rust
fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(exit_code(&err));
    }
}

fn run() -> Result<()> { ... }
```

`anyhow` does not appear anywhere in the workspace. Reintroducing it requires a new ADR.

### 4.3 Tests return `Result<(), Box<dyn Error>>`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn save_then_load_roundtrip() -> TestResult {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path().join("a");
        let m = fixture();
        m.save(&dir)?;
        let loaded = Meta::load(&dir)?;
        assert_eq!(loaded, m);
        Ok(())
    }

    #[test]
    fn rejects_non_directory() -> TestResult {
        let tmp = tempfile::NamedTempFile::new()?;
        let result = project_hash(tmp.path());
        assert!(matches!(result, Err(Error::ProjectPathInvalid(_))));
        Ok(())
    }
}
```

Negative tests use `assert!(matches!(result, Err(Error::Variant { .. })))`. Never `expect_err`.

### 4.4 Errors carry the offending value

```rust
// Bad
#[error("invalid score")]
InvalidScore,

// Good
#[error("invalid ats score: {0} (expected 0..=100)")]
InvalidAtsScore(u8),

// Good
#[error("ambiguous match for {path} (candidates: {candidates:?}); use --lang")]
AmbiguousMatch { path: PathBuf, candidates: Vec<String> },
```

## 5. Aggregate root with rich documentation

```rust
/// Aggregate root: Cv.
///
/// # Invariants
/// - Always has at least one section.
/// - Can only be published when `ats_score >= 70` (ADR-0003).
/// - `tokens_used` is immutable after creation.
///
/// # Emitted events
/// - [`CvGenerated`] — on [`Cv::create`]
/// - [`CvPublished`] — on [`Cv::publish`] when validation passes
///
/// # Consumers
/// - The `billing` crate listens to `CvGenerated` (handler: `billing::on_cv_generated`).
#[derive(Debug, Clone)]
pub struct Cv {
    id: CvId,
    user_id: UserId,
    sections: Vec<Section>,
    ats_score: u8,
    status: CvStatus,
    pending_events: Vec<DomainEvent>,
}

impl Cv {
    /// Creates a new draft CV. Emits `CvGenerated`.
    pub fn create(user_id: UserId, summary: String, tokens_used: u64) -> Self { ... }

    /// Publishes the CV. Requires `ats_score >= 70`. Emits `CvPublished`.
    pub fn publish(&mut self) -> Result<(), CvError> { ... }

    /// Consumes pending events. Called by the use case after `repo.save_with_events`.
    pub fn pull_events(&mut self) -> Vec<DomainEvent> {
        std::mem::take(&mut self.pending_events)
    }
}
```

## 6. Use cases as free functions

```rust
use tracing::instrument;

#[derive(Debug, thiserror::Error)]
pub enum GenerateCvError {
    #[error("domain error: {0}")]
    Domain(#[from] CvError),
    #[error("infra error: {0}")]
    Infra(#[from] InfraError),
}

pub struct GenerateCvInput {
    pub user_id: UserId,
    pub raw_data: String,
}

#[instrument(skip_all, fields(user_id = %input.user_id))]
pub async fn generate_cv(
    input: GenerateCvInput,
    repo: &impl CvRepository,
    llm: &impl LlmProvider,
) -> Result<Cv, GenerateCvError> {
    let output = llm.generate(&build_prompt(&input.raw_data)).await?;
    let mut cv = Cv::create(input.user_id, output.content, output.tokens_used);
    repo.save_with_events(&cv, &cv.pull_events()).await?;
    Ok(cv)
}
```

Rules:

- One file, one function.
- Dependencies as `&impl Trait` parameters.
- `#[instrument]` on every use case.
- Do **not** inject an `EventPublisher`. Publishing is infra (outbox poller).

## 7. Ports (traits) at the aggregate level

```rust
// crates/<ctx>/src/application/ports.rs

#[derive(Debug, thiserror::Error)]
pub enum InfraError {
    #[error("database error: {0}")]
    Database(String),
    #[error("not found")]
    NotFound,
}

#[async_trait::async_trait]
pub trait CvRepository {
    async fn save_with_events(&self, cv: &Cv, events: &[DomainEvent]) -> Result<(), InfraError>;
    async fn find_by_id(&self, id: CvId) -> Result<Option<Cv>, InfraError>;
    async fn find_by_user(&self, user_id: UserId) -> Result<Vec<Cv>, InfraError>;
}

#[async_trait::async_trait]
pub trait LlmProvider {
    async fn generate(&self, prompt: &str) -> Result<LlmOutput, InfraError>;
}
```

One trait per **aggregate** (Fowler PoEAA). Not one trait per query.

## 8. Domain events as public contracts

```rust
// crates/<ctx>/src/domain/events.rs

use serde::{Deserialize, Serialize};

/// PUBLIC CONTRACT between bounded contexts. Shape changes are breaking.
/// Stability policy: never mutate a published shape; deprecate the old name and
/// add a new one (`x.created.v2`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DomainEvent {
    CvGenerated(CvGenerated),
    CvPublished(CvPublished),
}

impl DomainEvent {
    /// Stable event name for logs and the outbox table.
    pub fn name(&self) -> &'static str {
        match self {
            Self::CvGenerated(_) => "cv.generated",
            Self::CvPublished(_) => "cv.published",
        }
    }
}
```

## 9. Testing fakes

Named fakes (not closures), living in `crates/<ctx>/src/testing.rs` behind a feature flag so other crates and integration tests can reuse them:

```rust
// Cargo.toml
// [features]
// testing = []

#[cfg(any(test, feature = "testing"))]
pub mod testing {
    pub struct FakeCvRepository {
        cvs: std::sync::Mutex<Vec<Cv>>,
        captured_events: std::sync::Mutex<Vec<DomainEvent>>,
    }

    impl FakeCvRepository {
        pub fn new() -> Self { ... }
        pub fn count(&self) -> usize { ... }
        pub fn captured_events(&self) -> Vec<DomainEvent> { ... }
    }

    #[async_trait::async_trait]
    impl CvRepository for FakeCvRepository {
        async fn save_with_events(&self, cv: &Cv, events: &[DomainEvent]) -> Result<(), InfraError> {
            // atomic in the fake too
            self.cvs.lock().unwrap().push(cv.clone());
            self.captured_events.lock().unwrap().extend_from_slice(events);
            Ok(())
        }
        // ...
    }
}
```

## 10. Things to NOT do (Rust)

1. **Don't use `anyhow`.** Anywhere. See base playbook §10 + the project's ADR.
2. **Don't `unwrap()` / `expect()`** in non-test code. Tests use `?` propagation.
3. **Don't `.clone()` to placate the borrow checker.** Refactor.
4. **Don't shell out via `bash -c "<string>"`.** Use `Command::new("docker").args([...])`.
5. **Don't store `Arc<dyn Trait>`** when a generic `&impl Trait` parameter works. Trait objects only when the choice is runtime.
6. **Don't `mod.rs`-game your re-exports.** `lib.rs` is the public surface; declare it there.
7. **Don't introduce `async_trait`** unless you actually need dynamic dispatch with async. Native async traits (Rust 1.75+) cover most cases.
8. **Don't break `cargo doc`.** Doc comments must be valid Markdown; broken intra-doc links fail the build.
