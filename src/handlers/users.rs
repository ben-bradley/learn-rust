use axum::{
    extract::{Json, Path, rejection::PathRejection},
    http::StatusCode,
};

use crate::error::AppError;
use crate::models::user::{CreateUserRequest, User};

pub async fn get_user(path: Result<Path<u32>, PathRejection>) -> Result<Json<User>, AppError> {
    let Path(user_id) = path?;

    if user_id == 0 {
        return Err(AppError::NotFound);
    }

    Ok(Json(User {
        id: user_id,
        name: "foo".to_string(),
        email: "bar".to_string(),
    }))
}

pub async fn create_user(Json(request): Json<CreateUserRequest>) -> Result<(StatusCode, Json<User>), AppError> {
    if request.name == "foobar" {
        return Err(AppError::NotFound);
    }

    Ok((StatusCode::CREATED, Json(User {
        id: 1,
        name: request.name,
        email: request.email,
    })))
}
