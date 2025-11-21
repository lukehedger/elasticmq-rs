use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug)]
pub struct CreateQueueRequest {
    #[serde(rename = "QueueName")]
    pub queue_name: String,
}

#[derive(Deserialize, Debug)]
pub struct SendMessageRequest {
    #[serde(rename = "QueueUrl")]
    pub queue_url: String,
    #[serde(rename = "MessageBody")]
    pub message_body: String,
}

#[derive(Deserialize, Debug)]
pub struct ReceiveMessageRequest {
    #[serde(rename = "QueueUrl")]
    pub queue_url: String,
    #[serde(rename = "MaxNumberOfMessages")]
    pub max_number_of_messages: Option<i32>,
    #[serde(rename = "VisibilityTimeout")]
    pub visibility_timeout: Option<i32>,
    #[serde(rename = "WaitTimeSeconds")]
    pub wait_time_seconds: Option<i32>,
}

#[derive(Deserialize, Debug)]
pub struct DeleteMessageRequest {
    #[serde(rename = "QueueUrl")]
    pub queue_url: String,
    #[serde(rename = "ReceiptHandle")]
    pub receipt_handle: String,
}

#[derive(Debug, Serialize)]
#[serde(rename = "CreateQueueResponse")]
pub struct CreateQueueResponse {
    #[serde(rename = "CreateQueueResult")]
    pub result: CreateQueueResult,
    #[serde(rename = "ResponseMetadata")]
    pub metadata: ResponseMetadata,
}

#[derive(Debug, Serialize)]
pub struct CreateQueueResult {
    #[serde(rename = "QueueUrl")]
    pub queue_url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename = "SendMessageResponse")]
pub struct SendMessageResponse {
    #[serde(rename = "SendMessageResult")]
    pub result: SendMessageResult,
    #[serde(rename = "ResponseMetadata")]
    pub metadata: ResponseMetadata,
}

#[derive(Debug, Serialize)]
pub struct SendMessageResult {
    #[serde(rename = "MD5OfMessageBody")]
    pub md5_of_message_body: String,
    #[serde(rename = "MessageId")]
    pub message_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename = "ReceiveMessageResponse")]
pub struct ReceiveMessageResponse {
    #[serde(rename = "ReceiveMessageResult")]
    pub result: ReceiveMessageResult,
    #[serde(rename = "ResponseMetadata")]
    pub metadata: ResponseMetadata,
}

#[derive(Debug, Serialize)]
pub struct ReceiveMessageResult {
    #[serde(rename = "Message", default)]
    pub messages: Vec<MessageResponse>,
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    #[serde(rename = "MessageId")]
    pub message_id: String,
    #[serde(rename = "ReceiptHandle")]
    pub receipt_handle: String,
    #[serde(rename = "MD5OfBody")]
    pub md5_of_body: String,
    #[serde(rename = "Body")]
    pub body: String,
}

#[derive(Debug, Serialize)]
#[serde(rename = "DeleteMessageResponse")]
pub struct DeleteMessageResponse {
    #[serde(rename = "ResponseMetadata")]
    pub metadata: ResponseMetadata,
}

#[derive(Debug, Serialize)]
pub struct ResponseMetadata {
    #[serde(rename = "RequestId")]
    pub request_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename = "ErrorResponse")]
pub struct ErrorResponse {
    #[serde(rename = "Error")]
    pub error: SqsError,
    #[serde(rename = "RequestId")]
    pub request_id: String,
}

#[derive(Debug, Serialize)]
pub struct SqsError {
    #[serde(rename = "Type")]
    pub type_: String,
    #[serde(rename = "Code")]
    pub code: String,
    #[serde(rename = "Message")]
    pub message: String,
}
