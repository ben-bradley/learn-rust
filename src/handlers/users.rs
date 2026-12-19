use axum::{
    extract::{Json, Path, State, rejection::PathRejection},
    http::StatusCode,
};

use crate::error::AppError;
use crate::models::user::{CreateUserRequest, User};
use crate::state::UserStore;

pub async fn list_users(State(store): State<UserStore>) -> Json<Vec<User>> {
    let users = store.lock().unwrap();

    Json(users.values().cloned().collect())
}

pub async fn get_user(
    State(store): State<UserStore>,
    path: Result<Path<u32>, PathRejection>,
) -> Result<Json<User>, AppError> {
    let Path(user_id) = path?;
    let users = store.lock().unwrap();

    if user_id == 0 {
        return Err(AppError::NotFound);
    }

    users
        .get(&user_id)
        .cloned()
        .map(Json)
        .ok_or(AppError::NotFound)
}

pub async fn create_user(
    State(store): State<UserStore>,
    Json(request): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let mut users = store.lock().unwrap();
    let id = users.len() as u32 + 1;

    if request.name == "foobar" {
        return Err(AppError::NotFound);
    }

    let user = User {
        id,
        name: request.name,
        email: request.email,
    };

    users.insert(id, user.clone());

    Ok((StatusCode::CREATED, Json(user)))
}
