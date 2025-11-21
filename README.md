# ElasticMQ-RS

A Rust implementation of an in-memory, SQS-compatible message queue system, inspired by [ElasticMQ](https://github.com/softwaremill/elasticmq).

## Features

- **In-Memory Storage**: Fast and transient message storage.
- **SQS Compatibility**: Supports core SQS actions via `application/x-www-form-urlencoded` POST requests.
    - `CreateQueue`: Create a new queue.
    - `SendMessage`: Send a message to a queue.
    - `ReceiveMessage`: Receive messages with visibility timeout.
    - `DeleteMessage`: Delete a message using its receipt handle.
- **Visibility Timeout**: Automatically hides messages from other consumers for a specified duration after being received.

## Getting Started

### Prerequisites

- Rust (latest stable)
- Bun (for running the verification script)

### Running the server

Run the server:

```sh
cargo run
```

The server will start listening on `http://0.0.0.0:9324`.

### Testing the implementation

A TypeScript verification script is provided to demonstrate and verify the core functionality.

1.  Ensure the server is running.
2.  Run the script using Bun:
    ```sh
    bun verify.ts
    ```

This script will:
1.  Create a queue named `test-queue-ts`.
2.  Send a message "Hello, ElasticMQ Rust from TypeScript!".
3.  Receive the message and print its details.
4.  Delete the message using the receipt handle.

## API Documentation

See [openapi.yaml](openapi.yaml) for the OpenAPI specification of the supported endpoints.
