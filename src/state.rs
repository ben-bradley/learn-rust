use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::models::user::User;

pub type UserStore = Arc<Mutex<HashMap<u32, User>>>;

pub fn new_user_store() -> UserStore {
    Arc::new(Mutex::new(HashMap::new()))
}

