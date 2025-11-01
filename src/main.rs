use axum::{Router, extract::Query, http::StatusCode, response::Json, routing::get};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct GreetingResponse {
    greeting: String,
}

#[derive(Deserialize)]
struct HelloQuery {
    name: Option<String>,
}

async fn hello_handler(Query(params): Query<HelloQuery>) -> Json<GreetingResponse> {
    let name = params.name.unwrap_or_else(|| "World".to_string());
    Json(GreetingResponse {
        greeting: format!("hello {}", name),
    })
}

async fn health_handler() -> StatusCode {
    StatusCode::OK
}

#[tokio::main]
async fn main() {
    // Build our application with routes
    let app = Router::new()
        .route("/hello", get(hello_handler))
        .route("/health", get(health_handler));

    // Determine the port to bind to
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("PORT must be a valid number");

    let addr = format!("0.0.0.0:{}", port);
    println!("Server starting on {}", addr);

    // Run the server
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => {
            println!("Successfully bound to {}", addr);
            listener
        }
        Err(e) => {
            eprintln!("Failed to bind to {}: {}", addr, e);
            std::process::exit(1);
        }
    };

    println!("Server running on {}", addr);

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("Server error: {}", e);
        std::process::exit(1);
    }
}
