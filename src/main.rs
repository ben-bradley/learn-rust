mod error;
mod handlers;
mod models;
mod state;

use axum::{
    Router,
    routing::{get, post},
};
use handlers::users::{create_user, get_user, list_users};
use lambda_http::{Error, run};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let store = state::new_user_store();

    let app = Router::new()
        .route(
            "/",
            get(|| async { "Hello, World! I know where you sleep! But you can trust me ;)\n" }),
        )
        .route("/users", post(create_user).get(list_users))
        .route("/users/{id}", get(get_user))
        .with_state(store);

    run(app).await
}
