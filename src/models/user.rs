use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}

#[derive(Serialize, Clone)]
pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
}
