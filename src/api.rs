use axum::{
    extract::{Form, State},
    response::{IntoResponse, Response},
    http::StatusCode,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::models::*;
use crate::queue::Queue;
use uuid::Uuid;
use serde::Deserialize;

pub struct AppState {
    pub queues: Mutex<HashMap<String, Queue>>,
    pub base_url: String,
}

#[derive(Deserialize, Debug)]
pub struct CommonRequest {
    #[serde(rename = "Action")]
    pub action: String,
    #[serde(flatten)]
    pub params: HashMap<String, String>,
}

pub async fn handle_request(
    State(state): State<Arc<AppState>>,
    Form(params): Form<HashMap<String, String>>,
) -> Response {
    let action = params.get("Action").map(|s| s.as_str()).unwrap_or("");
    
    match action {
        "CreateQueue" => create_queue(state, params).await,
        "SendMessage" => send_message(state, params).await,
        "ReceiveMessage" => receive_message(state, params).await,
        "DeleteMessage" => delete_message(state, params).await,
        _ => (StatusCode::BAD_REQUEST, "Unknown Action").into_response(),
    }
}

async fn create_queue(state: Arc<AppState>, params: HashMap<String, String>) -> Response {
    let queue_name = match params.get("QueueName") {
        Some(name) => name,
        None => return (StatusCode::BAD_REQUEST, "Missing QueueName").into_response(),
    };

    let mut queues = state.queues.lock().unwrap();
    if !queues.contains_key(queue_name) {
        let url = format!("{}/queue/{}", state.base_url, queue_name);
        let queue = Queue::new(queue_name.clone(), url.clone());
        queues.insert(queue_name.clone(), queue);
    }

    let url = format!("{}/queue/{}", state.base_url, queue_name);
    let response = CreateQueueResponse {
        result: CreateQueueResult { queue_url: url },
        metadata: ResponseMetadata { request_id: Uuid::new_v4().to_string() },
    };

    serialize_response(response)
}

async fn send_message(state: Arc<AppState>, params: HashMap<String, String>) -> Response {
    let queue_url = match params.get("QueueUrl") {
        Some(url) => url,
        None => return (StatusCode::BAD_REQUEST, "Missing QueueUrl").into_response(),
    };
    let message_body = match params.get("MessageBody") {
        Some(body) => body,
        None => return (StatusCode::BAD_REQUEST, "Missing MessageBody").into_response(),
    };

    let queue_name = queue_url.split('/').last().unwrap_or("");
    let mut queues = state.queues.lock().unwrap();
    
    if let Some(queue) = queues.get_mut(queue_name) {
        let msg = queue.send_message(message_body.clone());
        let response = SendMessageResponse {
            result: SendMessageResult {
                md5_of_message_body: format!("{:x}", md5::compute(message_body)),
                message_id: msg.id,
            },
            metadata: ResponseMetadata { request_id: Uuid::new_v4().to_string() },
        };
        serialize_response(response)
    } else {
        (StatusCode::NOT_FOUND, "Queue not found").into_response()
    }
}

async fn receive_message(state: Arc<AppState>, params: HashMap<String, String>) -> Response {
    let queue_url = match params.get("QueueUrl") {
        Some(url) => url,
        None => return (StatusCode::BAD_REQUEST, "Missing QueueUrl").into_response(),
    };
    let max_messages = params.get("MaxNumberOfMessages")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1);
    let visibility_timeout = params.get("VisibilityTimeout")
        .and_then(|s| s.parse::<i32>().ok());

    let queue_name = queue_url.split('/').last().unwrap_or("");
    let mut queues = state.queues.lock().unwrap();

    if let Some(queue) = queues.get_mut(queue_name) {
        let messages = queue.receive_messages(max_messages, visibility_timeout);
        let message_responses = messages.into_iter().map(|msg| MessageResponse {
            message_id: msg.id,
            receipt_handle: msg.receipt_handle,
            md5_of_body: format!("{:x}", md5::compute(&msg.body)),
            body: msg.body,
        }).collect();

        let response = ReceiveMessageResponse {
            result: ReceiveMessageResult { messages: message_responses },
            metadata: ResponseMetadata { request_id: Uuid::new_v4().to_string() },
        };
        serialize_response(response)
    } else {
        (StatusCode::NOT_FOUND, "Queue not found").into_response()
    }
}

async fn delete_message(state: Arc<AppState>, params: HashMap<String, String>) -> Response {
    let queue_url = match params.get("QueueUrl") {
        Some(url) => url,
        None => return (StatusCode::BAD_REQUEST, "Missing QueueUrl").into_response(),
    };
    let receipt_handle = match params.get("ReceiptHandle") {
        Some(handle) => handle,
        None => return (StatusCode::BAD_REQUEST, "Missing ReceiptHandle").into_response(),
    };

    let queue_name = queue_url.split('/').last().unwrap_or("");
    let mut queues = state.queues.lock().unwrap();

    if let Some(queue) = queues.get_mut(queue_name) {
        queue.delete_message(receipt_handle);
        let response = DeleteMessageResponse {
            metadata: ResponseMetadata { request_id: Uuid::new_v4().to_string() },
        };
        serialize_response(response)
    } else {
        (StatusCode::NOT_FOUND, "Queue not found").into_response()
    }
}

fn serialize_response<T: serde::Serialize>(response: T) -> Response {
    match quick_xml::se::to_string(&response) {
        Ok(xml) => (StatusCode::OK, xml).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Serialization Error").into_response(),
    }
}
