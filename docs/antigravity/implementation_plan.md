# Implementation Plan - ElasticMQ in Rust

Build an in-memory, SQS-compatible message queue system in Rust.

## User Review Required

> [!IMPORTANT]
> This implementation will focus on the core SQS API actions: `CreateQueue`, `SendMessage`, `ReceiveMessage`, `DeleteMessage`.
> It will be in-memory only for the first version (no persistence).

## Proposed Changes

### Project Structure

#### [NEW] [Cargo.toml](file:///Users/gblusthe/.gemini/antigravity/scratch/elasticmq-rs/Cargo.toml)
- Add dependencies: `axum`, `tokio`, `serde`, `serde_derive`, `quick-xml`, `uuid`, `chrono`, `tracing`, `tracing-subscriber`.

#### [NEW] [src/main.rs](file:///Users/gblusthe/.gemini/antigravity/scratch/elasticmq-rs/src/main.rs)
- Entry point.
- Setup `axum` router.
- Initialize in-memory state.

#### [NEW] [src/queue.rs](file:///Users/gblusthe/.gemini/antigravity/scratch/elasticmq-rs/src/queue.rs)
- Define `Queue` struct.
- Define `Message` struct.
- Implement core queue logic (push, pop with visibility timeout, delete).

#### [NEW] [src/api.rs](file:///Users/gblusthe/.gemini/antigravity/scratch/elasticmq-rs/src/api.rs)
- Handle SQS actions.
- Parse form-urlencoded requests (SQS uses POST with form data).
- Generate XML responses.

#### [NEW] [src/models.rs](file:///Users/gblusthe/.gemini/antigravity/scratch/elasticmq-rs/src/models.rs)
- Request/Response structs for Serde.

## Verification Plan

### Automated Tests
- Unit tests for `queue.rs` logic (visibility timeout, FIFO order).
- Integration tests using `reqwest` to hit the local server and verify SQS behavior.

### Manual Verification
- Run the server.
- Use `curl` or a python script (boto3) to interact with it.
