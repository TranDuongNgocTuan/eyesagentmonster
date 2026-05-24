// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use axum::{
    extract::Json,
    http::Method,
    response::IntoResponse,
    routing::post,
    Router,
};
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};

#[derive(Deserialize)]
struct AIRequest {
    prompt: String,
}

#[derive(Serialize)]
struct AIResponse {
    response: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

async fn ask_ai(prompt: &str) -> Result<String, String> {
    // TODO: gọi OpenAI ở đây
    Ok(format!("AI response for: {}", prompt))
}

async fn ai_handler(
    Json(payload): Json<AIRequest>,
) -> impl IntoResponse {
    println!("Received prompt: {}", payload.prompt);

    match ask_ai(&payload.prompt).await {
        Ok(ai_response) => {
            println!("AI Response: {}", ai_response);

            Json(AIResponse {
                response: ai_response,
            })
            .into_response()
        }

        Err(err) => {
            eprintln!("Error occurred: {}", err);

            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: err,
                }),
            )
                .into_response()
        }
    }
}

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    let app = Router::new()
        .route("/ai", post(ai_handler))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Server running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}