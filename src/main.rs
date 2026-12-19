mod error;
mod handlers;
mod models;

use axum::{
    Router,
    routing::{get, post},
};
use handlers::users;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!\n" }))
        .route("/users/{id}", get(users::get_user))
        .route("/users", post(users::create_user));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on port 3000");
    axum::serve(listener, app).await.unwrap();
}
