use axum::{
    Json,
    extract::rejection::PathRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub enum AppError {
    InvalidPath(PathRejection),
    NotFound,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::InvalidPath(err) => (
                StatusCode::BAD_REQUEST,
                format!("Invalid path parameter: {err}"),
            ),
            AppError::NotFound => (StatusCode::NOT_FOUND, "User not found".to_string()),
        };

        (status, Json(json!({ "error": msg }))).into_response()
    }
}

impl From<PathRejection> for AppError {
    fn from(err: PathRejection) -> Self {
        AppError::InvalidPath(err)
    }
}
