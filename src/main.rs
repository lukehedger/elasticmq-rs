use axum::{
    routing::post,
    Router,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::net::SocketAddr;

mod models;
mod queue;
mod api;

use api::AppState;

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState {
        queues: Mutex::new(HashMap::new()),
        base_url: "http://localhost:9324".to_string(),
    });

    let app = Router::new()
        .route("/", post(api::handle_request))
        .route("/queue/:queue_name", post(api::handle_request)) // SQS often uses queue URL as endpoint
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 9324));
    println!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
