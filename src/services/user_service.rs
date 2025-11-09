use crate::dto::{CreateUserRequest, UpdateUserRequest, UserResponse};
use crate::models::user::{NewUser, MongoUser};
use crate::repositories::UserRepository;
use std::sync::Arc;

pub struct UserService {
    repository: Arc<UserRepository>,
    use_mongodb: bool,
}

impl UserService {
    pub fn new(repository: Arc<UserRepository>, use_mongodb: bool) -> Self {
        Self {
            repository,
            use_mongodb,
        }
    }

    pub async fn create_user(&self, request: CreateUserRequest) -> Result<UserResponse, String> {
        // Hash password (in production, use bcrypt or argon2)
        let password_hash = format!("hashed_{}", request.password);

        if self.use_mongodb {
            let mongo_user = MongoUser {
                id: None,
                email: request.email,
                username: request.username,
                password_hash,
                full_name: request.full_name,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };

            match self.repository.create_mongo(mongo_user).await {
                Ok(user) => Ok(UserResponse {
                    id: user.id.unwrap().to_string(),
                    email: user.email,
                    username: user.username,
                    full_name: user.full_name,
                    created_at: user.created_at.to_rfc3339(),
                    updated_at: user.updated_at.to_rfc3339(),
                }),
                Err(e) => Err(format!("Failed to create user: {}", e)),
            }
        } else {
            let new_user = NewUser {
                email: request.email,
                username: request.username,
                password_hash,
                full_name: request.full_name,
            };

            match self.repository.create_sql(new_user) {
                Ok(user) => Ok(UserResponse {
                    id: user.id.to_string(),
                    email: user.email,
                    username: user.username,
                    full_name: user.full_name,
                    created_at: user.created_at,
                    updated_at: user.updated_at,
                }),
                Err(e) => Err(format!("Failed to create user: {}", e)),
            }
        }
    }

    pub async fn get_user(&self, user_id: &str) -> Result<UserResponse, String> {
        if self.use_mongodb {
            match self.repository.find_by_id_mongo(user_id).await {
                Ok(Some(user)) => Ok(UserResponse {
                    id: user.id.unwrap().to_string(),
                    email: user.email,
                    username: user.username,
                    full_name: user.full_name,
                    created_at: user.created_at.to_rfc3339(),
                    updated_at: user.updated_at.to_rfc3339(),
                }),
                Ok(None) => Err("User not found".to_string()),
                Err(e) => Err(format!("Failed to fetch user: {}", e)),
            }
        } else {
            let id = user_id.parse::<i32>().map_err(|_| "Invalid user ID")?;
            match self.repository.find_by_id_sql(id) {
                Ok(user) => Ok(UserResponse {
                    id: user.id.to_string(),
                    email: user.email,
                    username: user.username,
                    full_name: user.full_name,
                    created_at: user.created_at,
                    updated_at: user.updated_at,
                }),
                Err(_) => Err("User not found".to_string()),
            }
        }
    }

    pub async fn list_users(&self) -> Result<Vec<UserResponse>, String> {
        if self.use_mongodb {
            match self.repository.list_all_mongo().await {
                Ok(users) => Ok(users
                    .into_iter()
                    .map(|user| UserResponse {
                        id: user.id.unwrap().to_string(),
                        email: user.email,
                        username: user.username,
                        full_name: user.full_name,
                        created_at: user.created_at.to_rfc3339(),
                        updated_at: user.updated_at.to_rfc3339(),
                    })
                    .collect()),
                Err(e) => Err(format!("Failed to fetch users: {}", e)),
            }
        } else {
            match self.repository.list_all_sql() {
                Ok(users) => Ok(users
                    .into_iter()
                    .map(|user| UserResponse {
                        id: user.id.to_string(),
                        email: user.email,
                        username: user.username,
                        full_name: user.full_name,
                        created_at: user.created_at,
                        updated_at: user.updated_at,
                    })
                    .collect()),
                Err(e) => Err(format!("Failed to fetch users: {}", e)),
            }
        }
    }

    pub async fn update_user(&self, user_id: &str, request: UpdateUserRequest) -> Result<UserResponse, String> {
        if self.use_mongodb {
            // MongoDB update implementation would go here
            Err("MongoDB update not implemented in this example".to_string())
        } else {
            let id = user_id.parse::<i32>().map_err(|_| "Invalid user ID")?;
            match self.repository.update_sql(id, request.email, request.full_name) {
                Ok(user) => Ok(UserResponse {
                    id: user.id.to_string(),
                    email: user.email,
                    username: user.username,
                    full_name: user.full_name,
                    created_at: user.created_at,
                    updated_at: user.updated_at,
                }),
                Err(e) => Err(format!("Failed to update user: {}", e)),
            }
        }
    }

    pub async fn delete_user(&self, user_id: &str) -> Result<String, String> {
        if self.use_mongodb {
            match self.repository.delete_mongo(user_id).await {
                Ok(count) if count > 0 => Ok("User deleted successfully".to_string()),
                Ok(_) => Err("User not found".to_string()),
                Err(e) => Err(format!("Failed to delete user: {}", e)),
            }
        } else {
            let id = user_id.parse::<i32>().map_err(|_| "Invalid user ID")?;
            match self.repository.delete_sql(id) {
                Ok(count) if count > 0 => Ok("User deleted successfully".to_string()),
                Ok(_) => Err("User not found".to_string()),
                Err(e) => Err(format!("Failed to delete user: {}", e)),
            }
        }
    }
}
