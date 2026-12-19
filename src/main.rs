mod error;
mod handlers;
mod models;
mod state;

use axum::{
    Router,
    routing::{get, post},
};
use handlers::users::{create_user, get_user, list_users};

#[tokio::main]
async fn main() {
    let store = state::new_user_store();

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!\n" }))
        .route("/users", post(create_user).get(list_users))
        .route("/users/{id}", get(get_user))
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on port 3000");
    axum::serve(listener, app).await.unwrap();
}
