// Utility functions can be added here
// For example: password hashing, JWT token generation, etc.

use std::env;

pub fn get_env_var(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}
