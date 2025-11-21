# Walkthrough - ElasticMQ in Rust

I have implemented a basic, in-memory, SQS-compatible message queue server in Rust, similar to ElasticMQ.

## Features Implemented

- **CreateQueue**: Create new queues with a unique URL.
- **SendMessage**: Send text messages to a queue.
- **ReceiveMessage**: Receive messages with visibility timeout handling.
- **DeleteMessage**: Delete processed messages using receipt handles.
- **In-Memory Storage**: Fast, non-persistent storage.
- **Visibility Timeout**: Messages are hidden from other consumers while being processed.

## Verification Results

I verified the implementation using a Python script that simulates an SQS client.

### Test Run Output

```
Creating queue: test-queue
Status: 200
Response: <CreateQueueResponse><CreateQueueResult><QueueUrl>http://localhost:9324/queue/test-queue</QueueUrl></CreateQueueResult><ResponseMetadata><RequestId>...</RequestId></ResponseMetadata></CreateQueueResponse>

Sending message to http://localhost:9324/queue/test-queue
Status: 200
Response: <SendMessageResponse><SendMessageResult><MD5OfMessageBody>...</MD5OfMessageBody><MessageId>...</MessageId></SendMessageResult><ResponseMetadata><RequestId>...</RequestId></ResponseMetadata></SendMessageResponse>

Receiving message from http://localhost:9324/queue/test-queue
Status: 200
Response: <ReceiveMessageResponse><ReceiveMessageResult><Message><MessageId>...</MessageId><ReceiptHandle>...</ReceiptHandle><MD5OfBody>...</MD5OfBody><Body>Hello, ElasticMQ Rust!</Body></Message></ReceiveMessageResult><ResponseMetadata><RequestId>...</RequestId></ResponseMetadata></ReceiveMessageResponse>

Got receipt handle: ...
Deleting message from http://localhost:9324/queue/test-queue with handle ...
Status: 200
Response: <DeleteMessageResponse><ResponseMetadata><RequestId>...</RequestId></ResponseMetadata></DeleteMessageResponse>

Verification Successful!
```

## How to Run

1.  **Start the Server**:
    ```bash
    cd elasticmq-rs
    cargo run
    ```
    The server listens on `0.0.0.0:9324`.

2.  **Run Verification Script (Python)**:
    ```bash
    python3 verify.py
    ```

3.  **Run Verification Script (TypeScript)**:
    ```bash
    bun verify.ts
    ```
